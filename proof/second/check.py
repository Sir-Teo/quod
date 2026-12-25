#!/usr/bin/env python3
"""The second checker of the proof file, version 1. Written from FORMAT.md and base.txt alone, by an
author who has not seen the first one. Nothing but the standard library.

    python3 -I check.py FILE        says back what the file proves (exit 0), or refuses it (exit 1)

The numbers in the remarks are sections of FORMAT.md.
"""
import math
import os
import re
import sys
import threading

SIGNS, NAME_SIGNS, LABEL_SIGNS, DIGITS, BRACKETS = 4_000_000, 40, 100, 20_000, 2_000
KIND_SIZE, DEPTH, SIZE, SUPPOSITIONS = 200, 2_000, 1_000_000, 1_000
WORK, UNITS, EXPONENT, BINARY = 100_000_000, 20_000_000, 1_000_000, 70_000

RESERVED = set("""for all there is with the if then and or not above real natural means number truth value function from to
proved where about any alike shown refused quod proof letter word def let show can holds open end axiom base num bool fun some
inv pos nat true false""".split())


class Fault(Exception):
    def __init__(self, reason, note):
        super().__init__(reason)
        self.reason, self.note = reason, note


def need(ok, reason, note):
    if not ok:
        raise Fault(reason, note)


# ---- kinds (3): "num", "bool", in base.txt also "any", and pairs (A, B) for the functions from A to B

KSIZE = {}


def ksize(k):
    if isinstance(k, str):
        return 1
    if k not in KSIZE:
        KSIZE[k] = 1 + ksize(k[0]) + ksize(k[1])
    return KSIZE[k]


def fn(*kinds):
    k = kinds[-1]
    for a in reversed(kinds[:-1]):
        k = (a, k)
    return k


def kput(k, to):
    return to if k == "any" else k if isinstance(k, str) else (kput(k[0], to), kput(k[1], to))


def ksay(k):
    if isinstance(k, str):
        return {"num": "number", "bool": "truth value"}[k]
    a = ksay(k[0])
    return f"function from {a if isinstance(k[0], str) else '(' + a + ')'} to {ksay(k[1])}"


# ---- expressions (4). Bound places are counted from the inside (tag B), so names cannot matter. Equal expressions are one
# object, so "the same" is `is`. Every node is finished: `app` puts in, `lam` shortens, and nothing else makes these two tags.

class Node:
    __slots__ = ("tag", "a", "b", "kind", "size", "depth", "loose", "free", "risk", "words")


NONE = frozenset()
NODES = {}
PUT = {}


def node(tag, a, b, kind, size=1, depth=0, loose=0, free=NONE, risk=False, words=NONE):
    key = (tag, id(a), id(b)) if tag == "A" else (tag, kind, id(a)) if tag == "F" else (tag, a, b, kind)
    n = NODES.get(key)
    if n is None:
        need(ksize(kind) <= KIND_SIZE, "LIMIT", "a kind is too large")
        need(size <= SIZE, "LIMIT", "an expression is too large")
        need(depth <= DEPTH, "LIMIT", "an expression is too deep")
        n = Node()
        n.tag, n.a, n.b, n.kind, n.size, n.depth = tag, a, b, kind, size, depth
        n.loose, n.free, n.risk, n.words = loose, free, risk, words
        if tag == "L":
            n.free = frozenset((n,))
        NODES[key] = n
    return n


def union(s, t):
    return s if t <= s else t if s <= t else s | t


def bound(i, kind):
    return node("B", i, None, kind, loose=i + 1)


def letter(name, kind):
    return node("L", name, None, kind)


def number(p, q=1):
    return node("N", p, q, "num")


def word(name, kind, of_file=False):
    return node("W", name, None, kind, risk=name in ("inv", "^", "<", "<=", "the"), words=frozenset((name,)) if of_file else NONE)


FRESH = [0]


def fresh(kind):
    """A new letter, for opening a function. No letter of a file is a number."""
    FRESH[0] += 1
    return letter(FRESH[0], kind)


def pair(f, x):
    """f applied to x, where f is not of the form `fun`."""
    return node("A", f, x, f.kind[1], 1 + f.size + x.size, 1 + max(f.depth, x.depth), max(f.loose, x.loose),
                union(f.free, x.free), f.risk or x.risk, union(f.words, x.words))


def lam(kind, body):
    if body.tag == "A" and body.b.tag == "B" and body.b.a == 0 and not uses(body.a, 0):
        return move(body.a, -1, 1)
    return node("F", body, None, (kind, body.kind), 1 + body.size, 1 + body.depth, max(0, body.loose - 1), body.free, body.risk, body.words)


def uses(t, i):
    """Does the place that is bound i functions further out occur in t?"""
    seen = set()

    def go(t, i):
        if t.loose <= i or (t, i) in seen:
            return False
        seen.add((t, i))
        return t.a == i if t.tag == "B" else go(t.a, i + 1) if t.tag == "F" else go(t.a, i) or go(t.b, i)
    return go(t, i)


def move(t, by, cut):
    """The places bound outside t, from the one with number `cut` on, get `by` functions more (or less) around them."""
    memo = {}

    def go(t, cut):
        if t.loose <= cut or by == 0:
            return t
        if (t, cut) not in memo:
            memo[t, cut] = (bound(t.a + by, t.kind) if t.tag == "B" else lam(t.kind[0], go(t.a, cut + 1)) if t.tag == "F"
                            else pair(go(t.a, cut), go(t.b, cut)))
        return memo[t, cut]
    return go(t, cut)


def put(body, v):
    """`put` of section 4 for the outermost bound place of body: the result, and the work (11) of it and all that follow."""
    if (body, v) in PUT:
        return PUT[body, v]
    memo = {}

    def go(t, i):
        if t.loose <= i:
            return t, 0
        if (t, i) in memo:
            return memo[t, i]
        if t.tag == "B":
            r = move(v, i, 0) if t.a == i else bound(t.a - 1, t.kind), 0
        elif t.tag == "F":
            b, w = go(t.a, i + 1)
            r = lam(t.kind[0], b), w
        else:
            f, w1 = go(t.a, i)
            x, w2 = go(t.b, i)
            y, w3 = apply(f, x)
            need(w1 + w2 + w3 <= WORK, "LIMIT", "putting in takes too much work")
            r = y, w1 + w2 + w3
        memo[t, i] = r
        return r
    r, w = go(body, 0)
    PUT[body, v] = r, w + body.size
    return PUT[body, v]


def apply(f, x):
    return put(f.a, x) if f.tag == "F" else (pair(f, x), 0)


def app(f, *things):
    """Applied where the work is not counted."""
    for x in things:
        f = apply(f, x)[0]
    return f


def rebuild(t, leaf):
    """t with leaf(x) for its letters, words and numbers, finished again; and the work of the putting in on the way."""
    memo = {}

    def go(t):
        if t not in memo:
            if t.tag == "F":
                b, w = go(t.a)
                memo[t] = lam(t.kind[0], b), w
            elif t.tag == "A":
                (f, w1), (x, w2) = go(t.a), go(t.b)
                y, w3 = apply(f, x)
                need(w1 + w2 + w3 <= WORK, "LIMIT", "putting in takes too much work")
                memo[t] = y, w1 + w2 + w3
            else:
                memo[t] = (t if t.tag == "B" else leaf(t)), 0
        return memo[t]
    return go(t)


def fun(x, body):
    """`fun x body` for a letter x."""
    memo = {}

    def go(t, i):
        if x not in t.free:
            return t
        if (t, i) not in memo:
            memo[t, i] = bound(i, x.kind) if t is x else lam(t.kind[0], go(t.a, i + 1)) if t.tag == "F" else pair(go(t.a, i), go(t.b, i))
        return memo[t, i]
    return lam(x.kind, go(body, 0))


def with_kind(t, k):
    """t with k in place of `any`."""
    memo = {}

    def go(t):
        if t not in memo:
            memo[t] = (lam(kput(t.kind[0], k), go(t.a)) if t.tag == "F" else pair(go(t.a), go(t.b)) if t.tag == "A"
                       else node(t.tag, t.a, t.b, kput(t.kind, k), loose=t.loose, risk=t.risk, words=t.words))
        return memo[t]
    return go(t)


# ---- the words of the core

NNN, NNB, BBB = fn("num", "num", "num"), fn("num", "num", "bool"), fn("bool", "bool", "bool")
KINDS = {"=>": BBB, "&": BBB, "|": BBB, "~": fn("bool", "bool"), "False": "bool", "+": NNN, "*": NNN, "^": NNN, "inv": fn("num", "num"),
         "i": "num", "Pos": fn("num", "bool"), "Real": fn("num", "bool"), "Nat": fn("num", "bool"), "<": NNB, "<=": NNB}
CORE = {name: word(name, kind) for name, kind in KINDS.items()}
IF, AND, OR, NOT, FALSE, PLUS, TIMES, POWER, INV, POS, REAL, NAT = (
    CORE[w] for w in ("=>", "&", "|", "~", "False", "+", "*", "^", "inv", "Pos", "Real", "Nat"))
ZERO, MINUS = number(0), number(-1)
TAKES = {"=>": 2, "&": 2, "|": 2, "=": 2, "+": 2, "*": 2, "^": 2, "<": 2, "<=": 2, "~": 1, "all": 1, "some": 1, "the": 1, "inv": 1, "Pos": 1,
         "Real": 1, "Nat": 1, "False": 0, "i": 0}


def equal(k):
    return word("=", fn(k, k, "bool"))


def binder(name, k):
    return word(name, ((k, "bool"), k if name == "the" else "bool"))


def eq(s, t):
    return app(equal(s.kind), s, t)


def each(name, x, body):
    return app(binder(name, x.kind), fun(x, body))


def split(t):
    """The first part of an expression and the things it is applied to."""
    things = []
    while t.tag == "A":
        things.append(t.b)
        t = t.a
    return t, things[::-1]


def is_core(h):
    return h.tag == "W" and not h.words


def core(t):
    """(word, its things) if a word of the core has all its things here, else (None, ())."""
    # no word of the core takes more than two things, so the walk to the first part can stop there
    if t.tag == "A" and t.a.tag == "A" and is_core(t.a.a) and TAKES[t.a.a.a] == 2:
        return t.a.a.a, (t.a.b, t.b)
    if t.tag == "A" and is_core(t.a) and TAKES[t.a.a] == 1:
        return t.a.a, (t.b,)
    return None, ()


def two(t, name, reason, note):
    w, things = core(t)
    need(w == name, reason, note)
    return things


# ---- text (1) and names (2)

TOKEN = re.compile(r' +|#.*|([()])|"([^"]*)"|([^ ()"#]+)')
NAME = re.compile(r"[A-Za-z][A-Za-z0-9]*")
NUMBER = re.compile(r"(0|-?[1-9][0-9]*)(?:/([1-9][0-9]*))?")


class Label:
    def __init__(self, text):
        self.text = text


def parts_of(line):
    """The parts of a line: names and signs as str, a label as Label, a bracket as list."""
    for c in line:
        need(32 <= c <= 126, "SIGN", f"the byte {c} is not allowed")
    text, at, stack = line.decode("ascii"), 0, [[]]
    while at < len(text):
        m = TOKEN.match(text, at)
        need(m, "LABEL", "a label has no end")
        at = m.end()
        if m[1] == "(":
            stack.append([])
            need(len(stack) - 1 <= BRACKETS, "LIMIT", "too many open brackets")
        elif m[1]:
            need(len(stack) > 1, "BRACKET", ") without (")
            inner = stack.pop()
            need(len(inner) >= 2, "BRACKET", "a bracket around fewer than two parts")
            stack[-1].append(inner)
        elif m[2] is not None:
            need(len(stack) == 1, "LABEL", "a label inside a bracket")
            stack[0].append(Label(m[2]))
        elif m[3]:
            stack[-1].append(m[3])
    need(len(stack) == 1, "BRACKET", "( without )")
    return stack[0]


def shape(name):
    return name.translate(str.maketrans("iIloO", "11100")).replace("rn", "m").replace("vv", "w")


LOOKS = {shape(w).lower() for w in RESERVED if len(w) >= 3}


# ---- steps

class Step:
    """hyps |- says, the axioms behind it, and how it was made (for the translation to Lean)."""

    def __init__(self, hyps, says, axioms, how):
        need(len(hyps) <= SUPPOSITIONS, "LIMIT", "too many suppositions")
        self.hyps, self.says, self.axioms, self.how = hyps, says, axioms, how


# ---- multiplying out (7). A polynomial is ({term: whole number}, common denominator), a term a sorted tuple of (atom, exponent).

class Multiply:
    def __init__(self, spent):
        self.spent, self.memo, self.atoms = spent, {}, {}

    def measure(self, p):
        terms, den = p
        largest = max(den, max((abs(c) for c in terms.values()), default=1))
        return len(terms), max((len(t) for t in terms), default=0), largest.bit_length()

    def pay(self, a, b, product):
        (na, wa, ba), (nb, wb, bb) = self.measure(a), self.measure(b)
        self.spent += (na * nb if product else na + nb) * (1 + wa + wb + ba * bb // 4096)
        need(self.spent <= UNITS, "LIMIT", "multiplying out takes too long")

    def finish(self, terms, den):
        terms = {t: c for t, c in terms.items() if c}
        g = math.gcd(den, *terms.values())
        p = {t: c // g for t, c in terms.items()}, den // g
        need(self.measure(p)[2] <= BINARY, "LIMIT", "the numbers get too long")
        need(all(e <= EXPONENT for t in p[0] for _, e in t), "LIMIT", "an exponent gets too large")
        return p

    def add(self, a, b):
        self.pay(a, b, False)
        den = math.lcm(a[1], b[1])
        terms = {t: c * (den // a[1]) for t, c in a[0].items()}
        for t, c in b[0].items():
            terms[t] = terms.get(t, 0) + c * (den // b[1])
        return self.finish(terms, den)

    def times(self, a, b):
        self.pay(a, b, True)
        terms = {}
        for s, c in a[0].items():
            for t, d in b[0].items():
                m = dict(s)
                for atom, e in t:
                    m[atom] = m.get(atom, 0) + e
                m = tuple(sorted(m.items()))
                terms[m] = terms.get(m, 0) + c * d
        return self.finish(terms, a[1] * b[1])

    def out(self, t):
        if t not in self.memo:
            w, things = core(t)
            if t.tag == "N":
                r = {(): t.a} if t.a else {}, t.b
            elif w == "+":
                r = self.add(self.out(things[0]), self.out(things[1]))
            elif w == "*":
                r = self.times(self.out(things[0]), self.out(things[1]))
            elif w == "^" and things[1].tag == "N" and things[1].b == 1 and 0 <= things[1].a <= 1000:
                a, r = self.out(things[0]), ({(): 1}, 1)
                for _ in range(things[1].a):
                    r = self.times(r, a)
            else:
                r = {((self.atoms.setdefault(t, len(self.atoms)), 1),): 1}, 1
            self.memo[t] = r
        return self.memo[t]


# ---- the door (8)

def join(statements):
    r = statements[-1]
    for p in reversed(statements[:-1]):
        r = app(AND, p, r)
    return r


def known_parts(p):
    out, todo = set(), [p]
    while todo:
        p = todo.pop()
        out.add(p)
        w, things = core(p)
        if w == "&":
            todo += things
    return out


def asks(e, known):
    """What has to be proved so that e has a meaning, if the statements in `known` hold. `known` grows."""
    out = []

    def ask(p):
        if p not in known:
            known.add(p)
            out.append(p)

    def go(e):
        out.extend(asks(e, known))

    if not e.risk:      # none of inv ^ < <= the in it: no case below can ask for anything
        return out
    w, things = core(e)
    if w in ("=>", "&", "|"):
        p, q = things
        go(p)
        if w == "|":
            p = app(NOT, p)
        inner = asks(q, known | (known_parts(p) if w != "|" else {p}))
        if inner:
            out.append(app(IF, p, join(inner)))
    elif w in ("all", "some"):
        go(things[0])
    elif w == "inv":
        go(things[0])
        if things[0].tag != "N" or things[0].a == 0:
            ask(app(NOT, eq(things[0], ZERO)))
    elif w in ("<", "<="):
        go(things[0])
        go(things[1])
        for t in things:
            if t.tag != "N":
                ask(app(REAL, t))
    elif w == "^":
        b, n = things
        go(b)
        if n.tag == "N" and n.b == 1 and n.a >= 0:
            if n.a == 0 and (b.tag != "N" or b.a == 0):
                ask(app(NOT, eq(b, ZERO)))
        else:
            go(n)
            ask(app(NAT, n))
            ask(app(OR, app(NOT, eq(n, ZERO)), app(NOT, eq(b, ZERO))))
    elif w == "the":
        f = things[0]
        go(f)
        k = f.kind[0]
        ask(app(binder("some", k), f))
        u, v = fresh(k), fresh(k)
        ask(each("all", u, each("all", v, app(IF, app(f, u), app(IF, app(f, v), eq(u, v))))))
    elif e.tag == "F":
        x = fresh(e.kind[0])
        inner = asks(app(e, x), set(known))
        if inner:
            out.append(each("all", x, join(inner)))
    elif e.tag == "W":
        ask(FALSE)
    else:
        go(e.a)
        go(e.b)
    return out


def condition(e):
    """The statement that the condition of e can hold, or None if e has none."""
    w, things = core(e)
    if w == "all":
        y = fresh(things[0].kind[0])
        c = condition(app(things[0], y))
        return c and each("some", y, c)
    if w == "=>":
        c = condition(things[1])
        return app(AND, things[0], c) if c else things[0]
    return None


def single_product(t):
    w, things = core(t)
    if w in ("*", "inv"):
        return all(map(single_product, things))
    if w == "^":
        return single_product(things[0]) and things[1].tag == "N" and things[1].b == 1 and things[1].a >= 0
    return t.tag in "NL"


# ---- the reading of a file (5, 6, 8)

SPECIAL = {"fun", "all", "some", "the", "=", "-", "/"}
FOLD_LEFT, FOLD_RIGHT = {"+": PLUS, "*": TIMES}, {"=>": IF, "&": AND, "|": OR}
LINES = {"letter", "word", "def", "let", "show", "end", "axiom"}


class Reader:
    def __init__(self, base=None):
        self.base = base                # None while base.txt itself is read
        self.names = {}                 # name -> ("letter", node) | ("word", node) | ("let", node) | ("step", Step)
        self.axioms = base.axioms if base else {}
        self.defs = dict(base.defs) if base else {}     # word -> (the word as an expression, its meaning)
        self.opened = {}                # word of the file -> its meaning, opened
        self.supposed = {}              # statement -> (place of the first `as`, label)
        self.steps, self.work, self.units, self.shown, self.results = 0, 0, 0, [], []

    def pay(self, n):
        self.work += n
        need(self.work <= WORK, "LIMIT", "the file takes too much work")

    # -- parts

    def kind(self, p):
        if isinstance(p, list):
            need(len(p) == 3 and p[0] == "->", "KIND", "not a kind")
            k = self.kind(p[1]), self.kind(p[2])
            need(ksize(k) <= KIND_SIZE, "LIMIT", "a kind is too large")
            return k
        need(p in ("num", "bool") or p == "any" and not self.base, "KIND", "not a kind")
        return p

    def new_name(self, p, core_word=False):
        need(isinstance(p, str), "NAME", "a name must stand here")
        if core_word:
            return p
        need(NAME.fullmatch(p), "NAME", f"{p} is not a name")
        need(len(p) <= NAME_SIGNS, "LIMIT", "a name is too long")
        need(p != "i" and p.lower() not in RESERVED, "NAME", f"{p} is reserved")
        need(len(p) < 3 or shape(p).lower() not in LOOKS, "NAME", f"{p} looks like a reserved word")
        need(p not in self.names, "TAKEN", f"{p} is in use")
        return p

    def named(self, p, what, reason="UNKNOWN"):
        need(isinstance(p, str) and p in self.names and self.names[p][0] == what, reason, f"the name of a {what} must stand here")
        return self.names[p][1]

    def expr(self, p, inside=frozenset()):
        """A part as an expression. `inside`: the letters that are bound around it in this line."""
        if isinstance(p, str):
            return self.single(p)
        first = p[0] if isinstance(p[0], str) else None
        if first in ("fun", "all", "some", "the"):
            need(len(p) == 3, "KIND", f"{first} takes a letter and one expression")
            x = self.named(p[1], "letter", "LETTER")
            need(x not in inside, "LETTER", f"{x.a} is bound twice")
            body = self.expr(p[2], inside | {x})
            self.pay(body.size)
            need(first == "fun" or body.kind == "bool", "KIND", "a statement must stand here")
            f = fun(x, body)
            return f if first == "fun" else self.use(binder(first, x.kind), f)
        things = [self.expr(q, inside) for q in p[1:]]
        if first == "=":
            need(len(things) <= 2, "KIND", "= has two sides")
            return self.use(equal(things[0].kind), *things)
        if first == "-":
            need(len(things) <= 2, "KIND", "- takes one thing or two")
            last = self.use(TIMES, MINUS, things[-1])
            return last if len(things) == 1 else self.use(PLUS, things[0], last)
        if first == "/":
            need(len(things) == 2, "KIND", "/ takes two things")
            return self.use(TIMES, things[0], self.use(INV, things[1]))
        if first in FOLD_LEFT and len(things) > 2:
            r = things[0]
            for t in things[1:]:
                r = self.use(FOLD_LEFT[first], r, t)
            return r
        if first in FOLD_RIGHT and len(things) > 2:
            r = things[-1]
            for t in reversed(things[:-1]):
                r = self.use(FOLD_RIGHT[first], t, r)
            return r
        return self.use(self.expr(p[0], inside), *things)

    def single(self, p):
        if p[0].isdigit() or p[0] == "-" and p[1:2].isdigit():
            m = NUMBER.fullmatch(p)
            need(m, "NUMBER", f"{p[:40]} is not a number as it must be written")
            need(len(m[1].lstrip("-")) <= DIGITS and len(m[2] or "") <= DIGITS, "LIMIT", "a number is too long")
            a, b = int(m[1]), int(m[2] or 1)
            need(m[2] is None or a != 0 and b > 1 and math.gcd(a, b) == 1, "NUMBER", "a fraction must stand in lowest terms")
            return number(a, b)
        if p in CORE:
            return CORE[p]
        need(p not in SPECIAL, "UNKNOWN", f"{p} cannot stand alone")
        need(p in self.names and self.names[p][0] != "step", "UNKNOWN", f"{p} is not known here")
        return self.names[p][1]

    def use(self, f, *things):
        for x in things:
            need(isinstance(f.kind, tuple), "KIND", "something that takes nothing is applied")
            need(f.kind[0] == x.kind, "KIND", "the kinds do not fit")
            f, w = apply(f, x)
            self.pay(w)
        return f

    def part(self, p, statement=False):
        """An expression that is a whole part of a line."""
        t = self.expr(p)
        self.pay(t.size)
        need(not statement or t.kind == "bool", "KIND", "a statement must stand here")
        return t

    # -- lines

    def line(self, parts):
        first = parts[0]
        need(all(not isinstance(p, Label) for p in parts[:-1]) and
             (not isinstance(parts[-1], Label) or len(parts) == 4 and parts[1] == "as"),
             "LABEL", "a label at a wrong place")
        if first == "letter":
            need(len(parts) in (2, 3), "LINE", "letter NAME [KIND]")
            name = self.new_name(parts[1])
            self.names[name] = "letter", letter(name, self.kind(parts[2]) if len(parts) == 3 else "num")
        elif first == "word":
            need(len(parts) == 3, "LINE", "word NAME KIND")
            name = self.new_name(parts[1])
            self.names[name] = "word", word(name, self.kind(parts[2]), True)
        elif first == "def":
            need(len(parts) == 3, "LINE", "def NAME EXPRESSION")
            name = self.new_name(parts[1], not self.base)
            t = self.part(parts[2])
            need(not t.free, "LETTER", "a definition has a free letter")
            if self.base:
                self.names[name] = "word", word(name, t.kind, True)
                self.opened[name] = self.open(t)
            self.defs[name] = word(name, t.kind, bool(self.base)), t
        elif first == "let":
            need(len(parts) == 3, "LINE", "let NAME EXPRESSION")
            name = self.new_name(parts[1])
            self.names[name] = "let", self.part(parts[2])
        elif first == "axiom" and not self.base:
            t = self.part(parts[2], True)
            need(len(parts) == 3 and not t.free, "LINE", "axiom NAME EXPRESSION")
            self.axioms[parts[1]] = t
        elif first == "show":
            self.show(parts[1:])
        else:
            need(isinstance(first, str) and first not in LINES and len(parts) >= 2, "LINE", "not a line of a proof file")
            name = self.new_name(first)
            need(isinstance(parts[1], str) and "rule_" + parts[1] in Reader.__dict__, "UNKNOWN", "not a rule")
            step = getattr(self, "rule_" + parts[1])(parts[2:])
            self.pay(step.says.size)
            self.steps += 1
            self.names[name] = "step", step

    def open(self, t):
        self.pay(t.size)
        r, w = rebuild(t, lambda x: self.opened.get(x.a, x) if x.words else x) if t.words else (t, 0)
        self.pay(w)
        return r

    # -- the ten rules, and the two ways to quote (6)

    def count(self, args, least, most=None):
        need(len(args) >= least and (most is None or len(args) <= most), "LINE", "a wrong number of parts behind the rule")

    def step(self, p):
        return self.named(p, "step")

    def free_letter(self, p, h):
        x = self.named(p, "letter", "LETTER")
        need(all(x not in g.free for g in h.hyps), "SUPPOSED", f"something is supposed about {x.a}")
        self.pay(h.says.size)
        return x

    def rule_as(self, args):
        label = args.pop().text if args and isinstance(args[-1], Label) else None
        self.count(args, 1, 1)
        if label is not None:
            need(1 <= len(label), "LABEL", "an empty label")
            need(len(label) <= LABEL_SIGNS, "LIMIT", "a label is too long")
            need(label == " ".join(label.split()), "LABEL", "spaces at a wrong place in a label")
        p = self.part(args[0], True)
        self.supposed.setdefault(p, (len(self.supposed), label))
        return Step(frozenset((p,)), p, NONE, ("as",))

    def rule_im(self, args):
        self.count(args, 2, 2)
        p, h = self.part(args[0], True), self.step(args[1])
        return Step(h.hyps - {p}, app(IF, p, h.says), h.axioms, ("im", p, h))

    def rule_mp(self, args):
        self.count(args, 2)
        h, *ks = map(self.step, args)
        for k in ks:
            p, q = two(h.says, "=>", "FORM", "not an `if`")
            need(p is k.says, "PREMISE", "the premise is another statement")
            h = Step(h.hyps | k.hyps, q, h.axioms | k.axioms, ("mp", h, k))
        return h

    def rule_ge(self, args):
        self.count(args, 2, 2)
        h = self.step(args[1])
        x = self.free_letter(args[0], h)
        return Step(h.hyps, each("all", x, h.says), h.axioms, ("ge", x, h))

    def rule_sp(self, args):
        self.count(args, 2)
        h = self.step(args[0])
        for a in args[1:]:
            t = self.part(a)
            f, = two(h.says, "all", "FORM", "not a `for all`")
            need(f.kind[0] == t.kind, "KIND", "the kinds do not fit")
            says, w = apply(f, t)
            self.pay(w)
            h = Step(h.hyps, says, h.axioms, ("sp", h, t))
        return h

    def rule_rf(self, args):
        self.count(args, 1, 1)
        t = self.part(args[0])
        return Step(NONE, eq(t, t), NONE, ("rf",))

    def rule_rw(self, args):
        self.count(args, 3, 3)
        p, e, h = self.part(args[0]), self.step(args[1]), self.step(args[2])
        s, t = two(e.says, "=", "FORM", "not an equation")
        need(p.kind == (s.kind, "bool"), "KIND", "P must turn the two sides into statements")
        before, w = apply(p, s)
        self.pay(w)
        need(before is h.says, "PLACE", "P with the left side is another statement than that of the step")
        after, w = apply(p, t)
        self.pay(w)
        return Step(e.hyps | h.hyps, after, e.axioms | h.axioms, ("rw", p, e, h))

    def rule_ab(self, args):
        self.count(args, 2, 2)
        h = self.step(args[1])
        x = self.free_letter(args[0], h)
        s, t = two(h.says, "=", "FORM", "not an equation")
        return Step(h.hyps, eq(fun(x, s), fun(x, t)), h.axioms, ("ab", x, h))

    def rule_ri(self, args):
        self.count(args, 2, 2)
        s, t = self.part(args[0]), self.part(args[1])
        need(s.kind == t.kind == "num", "KIND", "numbers must stand here")
        m = Multiply(self.units)
        same = m.out(s) == m.out(t)
        self.units = m.spent
        need(same, "DIFFER", "multiplied out, the two sides differ")
        return Step(NONE, eq(s, t), NONE, ("ri", s, t))

    def rule_li(self, args):
        self.count(args, 1, 1)
        q = self.part(args[0])
        need(q.tag == "N" and q.a > 0, "POSITIVE", "not a written number above 0")
        return Step(NONE, app(POS, q), NONE, ("li", q))

    def quoted(self, args, says):
        """`any` replaced by the kind that is given; a kind must be there if and only if `any` is."""
        general = with_kind(says, "num") is not says
        need(general == (len(args) == 2), "KIND", "a kind is missing" if general else "no kind is wanted here")
        return with_kind(says, self.kind(args[1])) if general else says

    def rule_ax(self, args):
        self.count(args, 1, 2)
        need(isinstance(args[0], str) and args[0] in self.axioms, "UNKNOWN", "no such axiom")
        return Step(NONE, self.quoted(args, self.axioms[args[0]]), frozenset((args[0],)), ("ax", args[0]))

    def rule_df(self, args):
        self.count(args, 1, 2)
        need(isinstance(args[0], str) and args[0] in self.defs, "UNKNOWN", "no word with a definition")
        w, meaning = self.defs[args[0]]
        return Step(NONE, self.quoted(args, app(equal(w.kind), w, meaning)), NONE, ("df", args[0]))

    # -- show (8)

    def show(self, args):
        need(args, "LINE", "show STEP")
        at, found = 1, {}
        for w in ("means", "can"):
            if args[at:at + 1] == [w]:
                need(len(args) > at + 1, "LINE", f"{w} STEP")
                found[w], at = self.step(args[at + 1]), at + 2
        things = where = None
        if args[at:at + 1] == ["holds"]:
            stop = args.index("where", at) if "where" in args[at:] else len(args)
            things, where = args[at + 1:stop], args[stop + 1:]
            need(things and (stop == len(args) or where) and len(where) % 2 == 0, "LINE", "holds THING ... [where LETTER VALUE ...]")
        else:
            need(at == len(args), "LINE", "show STEP [means STEP] [can STEP] [holds ...]")
        c = self.step(args[0])
        ifs = sorted(c.hyps, key=lambda p: self.supposed[p][0])
        whole = c.says
        for p in reversed(ifs):
            whole = app(IF, p, whole)
        self.meaning(whole, found.get("means"))
        can = self.can(ifs, c, found.get("can"))
        open_ones = self.example(ifs, things, where)
        used = set().union(c.axioms, *(s.axioms for s in found.values()),
                           *(self.names[t][1].axioms for t in things or () if t != "open"))
        self.results.append(c)
        self.shown.append(Said(self, ifs, c.says).lines(open_ones, can, used))

    def meaning(self, whole, means):
        whole = self.open(whole)
        self.pay(whole.size * (1 + whole.depth))
        wanted = asks(whole, set())
        if not wanted:
            need(means is None, "MEANING", "nothing is asked, so `means` has no use")
            return
        wanted = join(wanted)
        need(means, "MEANING", "to be proved with `means`: " + Said(self, [], wanted).text(wanted))
        need(not means.hyps, "MEANING", "the step behind `means` has suppositions")
        need(self.open(means.says) is wanted, "MEANING", "`means` must prove: " + Said(self, [], wanted).text(wanted))

    def can(self, ifs, c, k):
        """None: there is no condition. Otherwise whether it was shown that it can hold."""
        r, supposed = c.says, frozenset().union(*(p.free for p in ifs))
        for x in reversed([x for x in self.letters() if x in r.free and x not in supposed]):
            r = each("all", x, r)
        wanted = condition(r)
        if wanted is None:
            need(k is None, "CONDITION", "there is no condition, so `can` has no use")
            return None
        if k is None:
            return False
        need(k.says is wanted, "CONDITION", "`can` must prove: " + Said(self, ifs, c.says).text(wanted))
        need(k.hyps <= c.hyps, "CONDITION", "the step behind `can` supposes something else")
        return True

    def letters(self):
        return [n for what, n in self.names.values() if what == "letter"]

    def example(self, ifs, things, where):
        """The suppositions that nobody showed to hold in the example."""
        values = {}
        for name, value in zip((where or [])[::2], (where or [])[1::2]):
            x, v = self.named(name, "letter", "LETTER"), self.part(value)
            need(x not in values, "EXAMPLE", f"{x.a} has two values")
            need(any(x in p.free for p in ifs), "EXAMPLE", f"nothing is supposed about {x.a}")
            need(x.kind == v.kind, "KIND", f"the value of {x.a} has another kind")
            values[x] = v
        units = {p: p.b for p in ifs if core(p)[0] == "Pos" and p.b.tag == "L" and p.b not in values}
        rest = [p for p in ifs if p not in units]
        for x, v in values.items():
            need(v.free <= set(units.values()), "EXAMPLE", f"the value of {x.a} has a letter that is no unit")
            need(not units or x.kind != "num" or single_product(v), "EXAMPLE", f"the value of {x.a} is not a single product")
        if things is None:
            return rest
        need(rest and len(things) == len(rest), "EXAMPLE", f"there are {len(rest)} suppositions to show")
        for name, p in zip(things, rest):
            if name != "open":
                s = self.step(name)
                for x, v in values.items():
                    p = app(fun(x, p), v) if x in p.free else p
                need(s.says is p, "EXAMPLE", f"{name} is not the supposition with the values put in")
                need(s.hyps <= units.keys(), "EXAMPLE", f"{name} supposes something else than units")
        return [p for name, p in zip(things, rest) if name == "open"]


# ---- what is said back (10)

class Said:
    def __init__(self, reader, ifs, then):
        self.r, self.ifs, self.then = reader, ifs, then
        self.letters = reader.letters()
        self.free = [x for x in self.letters if any(x in p.free for p in (*ifs, then))]
        self.words = [n for what, n in reader.names.values() if what == "word"]
        self.taken = {shape(x.a) for x in self.free} | {shape(w.a) for w in self.words}

    def lines(self, open_ones, can, used):
        out, r = [], self.r
        for p in self.ifs:
            label = r.supposed[p][1]
            out.append("IF      " + self.text(p) + (f'      (the file calls it "{label}")' if label else ""))
        out.append(("THEN    " if self.ifs else "PROVED  ") + self.text(self.then))
        seen, todo = set(), [w for p in (*self.ifs, self.then) for w in p.words]
        while todo:
            w = todo.pop()
            if w not in seen:
                seen.add(w)
                todo += r.defs[w][1].words if w in r.defs else ()
        wheres = [w for w in self.words if w.a in seen and w.a in r.defs]
        abouts = [w for w in self.words if w.a in seen and w.a not in r.defs]
        out += [f"WHERE   {w.a} means {self.text(r.defs[w.a][1])}" for w in wheres]
        out += [f"ABOUT   {w.a}: {ksay(w.kind)}. Nothing is known about it but what stands after IF" for w in abouts]
        kinds = {}
        for x in self.free:
            kinds.setdefault(x.kind, []).append(x.a)
        out += [f"ANY     {', '.join(names)}: {ksay(k)}" for k, names in kinds.items()]
        shapes = {}
        told = {x.a for x in (*wheres, *abouts, *self.free)}
        for name in r.names:
            if name in told:
                shapes.setdefault(shape(name), []).append(name)
        out += [f"ALIKE   {', '.join(names)}: different names" for names in shapes.values() if len(names) > 1]
        if self.ifs and not open_ones:
            out.append("An example in which all of this holds: checked.")
        out += ["NOT SHOWN that this can hold together with the rest: " + self.text(p) for p in open_ones]
        if can is not None:
            out.append("The condition can hold: checked." if can else "NOT SHOWN that the condition can ever hold.")
        out.append(f"  {r.steps} steps; axioms: {', '.join(a for a in r.axioms if a in used) or 'none'}")
        return "".join(line + "\n" for line in out)

    def text(self, t):
        return self.say(t, 0, {})

    def bind(self, f, around):
        """A function opened to be said: its letter with its kind, the body, and the names in use inside."""
        kind = f.kind[0]
        stem = {"num": "x", "bool": "p"}.get(kind, "f")

        def names():
            yield from (x.a for x in self.letters if x.kind == kind)
            yield stem
            n = 1
            while True:
                yield f"{stem}{n}"
                n += 1
        near = set(around.values())
        name = next(n for n in names() if shape(n) not in self.taken and shape(n) not in near)
        x = fresh(kind)
        # the new letter is said by its name; `around` also keeps the shapes in use
        inner = dict(around)
        inner[x] = shape(name)
        NAMES[x] = name
        return name + ("" if kind == "num" else f" ({ksay(kind)})"), app(f, x), inner

    def say(self, t, least, around):
        s, rank = self.ranked(t, around)
        return s if rank >= least else f"({s})"

    def ranked(self, t, around):
        def say(u, least):
            return self.say(u, least, around)
        if t.tag == "N":
            return (str(t.a) if t.b == 1 else f"{t.a}/{t.b}"), 11 if t.b == 1 and t.a >= 0 else 6
        head = t.a if t.tag == "A" else t
        w, things = core(t)
        if t.tag == "F" or w is None and is_core(head) and TAKES[head.a]:
            name, body, inner = self.bind(t, around)
            return f"{name} -> {self.say(body, 0, inner)}", 0
        if w in ("all", "some", "the"):
            name, body, inner = self.bind(things[0], around)
            body = self.say(body, 0, inner)
            return {"all": f"for all {name}: {body}", "some": f"there is {name} with {body}", "the": f"the {name} with {body}"}[w], 0
        if w in ("Pos", "Real", "Nat"):
            return say(things[0], 6) + {"Pos": " is above 0", "Real": " is real", "Nat": " is natural"}[w], 5
        if w == "~":
            return "not " + say(things[0], 5), 4
        if w == "inv":
            return "1/" + say(things[0], 8), 7
        if w:
            a, b = things
            v, inside = core(b)
            if w == "=>":
                return f"if {say(a, 2)} then {say(b, 1)}", 1
            if w == "+" and v == "*" and inside[0] is MINUS:
                return f"{say(a, 6)} - {say(inside[1], 7)}", 6
            if w == "*" and a is MINUS:
                return "-" + say(b, 10), 6
            if w == "*" and v == "inv":
                return f"{say(a, 7)}/{say(inside[0], 8)}", 7
            sign, left, right, rank = {"|": ("or", 3, 2, 2), "&": ("and", 4, 3, 3), "=": ("=", 6, 6, 5), "<": ("<", 6, 6, 5), "<=": ("<=", 6, 6, 5),
                                       "+": ("+", 6, 7, 6), "*": ("*", 7, 8, 7), "^": ("^", 10, 9, 9)}[w]
            return f"{say(a, left)} {sign} {say(b, right)}", rank
        if t.tag == "A":
            return f"{say(t.a, 11)}({say(t.b, 0)})", 11
        return NAMES.get(t, t.a), 11


NAMES = {}      # new letters that stand for bound places -> the name they are said with


# ---- the whole file

def lines_of(data):
    lines = data.split(b"\n")
    return lines[:-1] if len(lines) > 1 and lines[-1] == b"" else lines


def read(data, reader, first):
    """Reads all lines. Returns None, or the refusal (line, reason, note)."""
    if len(data) > SIGNS:
        return 1, "LIMIT", "the file is too long"
    lines, ended = lines_of(data), False
    if lines[0] != first:
        return 1, "FIRST", "the first line must be " + first.decode()
    for n, line in enumerate(lines[1:], 2):
        try:
            need(not ended, "END", "something stands behind `end`")
            parts = parts_of(line)
            if parts == ["end"]:
                need(reader.shown or not reader.base, "NOTHING", "nothing is shown")
                ended = True
            elif parts:
                reader.line(parts)
        except Fault as f:
            return n, f.reason, f.note
    return None if ended else (len(lines), "END", "`end` is missing")


def base():
    r = Reader()
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "base.txt"), "rb") as f:
        fault = read(f.read(), r, b"quod base 1")
    if fault:
        raise SystemExit(f"base.txt is damaged: line {fault[0]}: {fault[1]} {fault[2]}")
    r.nodes = dict(NODES)
    return r


def check(data, start=None):
    """(accepted, text, the reader with all steps). `start` saves the reading of base.txt; the expressions of the check before are forgotten."""
    start = start or base()
    for memory, first in ((NODES, start.nodes), (PUT, {}), (NAMES, {})):
        memory.clear()
        memory.update(first)
    r = Reader(start)
    fault = read(data, r, b"quod proof 1")
    return (False, "REFUSED in line {}: {} {}\n".format(*fault), r) if fault else (True, "\n".join(r.shown), r)


def deep(job):
    """Runs a job with room for expressions of the greatest depth, and gives back what it returns."""
    out, failed = [], []

    def work():
        try:
            out.append(job())
        except BaseException as e:      # handed on to whoever asked for the job
            failed.append(e)
    sys.set_int_max_str_digits(0)
    sys.setrecursionlimit(400_000)
    threading.stack_size(1 << 29)
    t = threading.Thread(target=work)
    t.start()
    t.join()
    if failed:
        raise failed[0]
    return out[0]


def main():
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    with open(sys.argv[1], "rb") as f:
        data = f.read()
    accepted, text, _ = deep(lambda: check(data))
    sys.stdout.write(text)
    return 0 if accepted else 1


if __name__ == "__main__":
    sys.exit(main())
