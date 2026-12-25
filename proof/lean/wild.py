#!/usr/bin/env python3
"""Writes proof files by playing with the rules at random, for judge.py.

    python3 -I wild.py SEED STEPS FOLDER HOWMANY

Nobody would prove such things. The files are there to find a place where the checker accepts a step that Lean refuses: letters
caught by a function, a function that is shortened too much, a supposition that is lost. judge.py gives Lean every step of a file, so
it does not matter which of them are shown at the end.
"""
import pathlib
import random
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "second"))
import check  # noqa: E402

KINDS = ["num", "bool", ("num", "num"), ("num", "bool"), ("bool", "bool"), ("num", ("num", "num")), ("num", ("num", "bool")),
         (("num", "bool"), "bool"), (("num", "num"), "num")]
AXIOMS = ["same", "choice num", "choice bool", "choice (-> num num)", "either", "inverse", "pos_add", "pos_mul", "pos_zero", "real_add",
          "real_inv", "complete", "i", "parts", "power_0", "power_1"]
WORDS = ["False", "~", "&", "|", "Real", "<", "<=", "Nat", "some num", "some bool", "some (-> num bool)", "Twice", "Odd"]


def kind_text(k):
    return k if isinstance(k, str) else f"(-> {kind_text(k[0])} {kind_text(k[1])})"


class Wild:
    def __init__(self, seed, base):
        self.rnd, self.reader = random.Random(seed), check.Reader(base)
        self.lines, self.steps, self.letters = ["quod proof 1"], [], {}
        for n, k in enumerate(KINDS):
            for m in range(4):
                self.add(f"letter {'abcdefghj'[n]}{m} {kind_text(k)}")
                self.letters.setdefault(k, []).append(f"{'abcdefghj'[n]}{m}")
        self.add("word W (-> num bool)")
        self.add("def Twice (fun c0 (fun a0 (c0 (c0 a0))))")
        self.add("def Odd (fun a0 (some a1 (& (W a1) (= a0 (+ a1 a1 1)))))")

    def add(self, line):
        try:
            self.reader.line(check.parts_of(line.encode()))
        except check.Fault:
            return False
        self.lines.append(line)
        return True

    # -- expressions as text

    def some(self, k, depth, near=()):
        """A random expression of the kind k. `near`: letters that are bound around it."""
        r = self.rnd
        inside = [x for x in near if x in self.letters.get(k, ())]
        if depth <= 0 or r.random() < 0.2:
            if inside and r.random() < 0.7:
                return r.choice(inside)
            if k == "num" and r.random() < 0.4:
                return r.choice(["0", "1", "2", "-1", "1/2", "i"])
            alone = [w for w, q in check.KINDS.items() if q == k and isinstance(k, tuple)]
            if alone and r.random() < 0.25:
                return r.choice(alone)
            if k in self.letters:
                return r.choice(self.letters[k])
        if isinstance(k, tuple) and k[0] in self.letters and r.random() < 0.7:
            free = [x for x in self.letters[k[0]] if x not in near]
            if free:
                x = r.choice(free)
                return f"(fun {x} {self.some(k[1], depth - 1, (*near, x))})"

        def sub(k):
            return self.some(k, depth - 1, near)
        if r.random() < 0.35:       # a function applied, often one that is put in at once
            a = r.choice([q for q in KINDS if (q, k) in KINDS] or ["num"])
            if (a, k) in KINDS:
                return f"({sub((a, k))} {sub(a)})"
        if k == "num":
            return r.choice([lambda: f"(+ {sub(k)} {sub(k)})", lambda: f"(* {sub(k)} {sub(k)})", lambda: f"(- {sub(k)} {sub(k)})",
                             lambda: f"(inv {sub(k)})", lambda: f"(^ {sub(k)} 2)", lambda: f"(^ {sub(k)} {sub(k)})",
                             lambda: self.bind("the", "num", depth, near)])()
        if k == "bool":
            q = r.choice(["num", "bool", ("num", "num"), ("num", "bool")])
            return r.choice([lambda: f"(=> {sub(k)} {sub(k)})", lambda: f"(& {sub(k)} {sub(k)})", lambda: f"(| {sub(k)} {sub(k)})",
                             lambda: f"(~ {sub(k)})", lambda: f"(= {sub(q)} {sub(q)})", lambda: f"(<= {sub('num')} {sub('num')})",
                             lambda: f"(Pos {sub('num')})", lambda: f"(W {sub('num')})", lambda: f"(Odd {sub('num')})",
                             lambda: self.bind("all", q, depth, near), lambda: self.bind("some", q, depth, near)])()
        if k in self.letters:
            return r.choice(self.letters[k])
        return self.text(check.each("all", check.letter("?", "num"), check.FALSE))

    def bind(self, word, k, depth, near):
        x = self.rnd.choice(self.letters[k])
        return self.some("bool" if word != "the" else "num", depth - 1, near) if x in near else f"({word} {x} {self.some('bool', depth - 1, (*near, x))})"

    def text(self, t, near=()):
        """An expression of the checker, written as in a file. None if there are not letters enough."""
        def go(u):
            r = self.text(u, near)
            if r is None:
                raise KeyError
            return r
        if t.tag == "N":
            return str(t.a) if t.b == 1 else f"{t.a}/{t.b}"
        if t.tag == "L":
            return t.a
        w, things = check.core(t)
        head = t.a if t.tag == "A" else t
        whole = w in ("all", "some", "the")
        if t.tag == "F" or whole or check.is_core(head) and head.a in ("all", "some", "the", "="):
            if head.tag == "W" and head.a == "=":
                if w == "=":
                    return f"(= {go(things[0])} {go(things[1])})"
                if t.tag == "A":
                    return f"(= {go(t.b)})"
            f = things[0] if whole else t
            names = [x for x in self.letters.get(f.kind[0], ()) if x not in near and all(x != y.a for y in f.free)]
            if not names:
                raise KeyError
            x = self.rnd.choice(names)
            body = check.app(f, check.letter(x, f.kind[0]))
            return f"({w if whole else 'fun'} {x} {self.text(body, (*near, x))})"
        return t.a if t.tag == "W" else f"({go(t.a)} {go(t.b)})"

    def hide(self, t, s, x):
        """t with the letter x at some of the places where s stands."""
        if t is s and self.rnd.random() < 0.8:
            return x
        if t.tag == "A":
            return check.apply(self.hide(t.a, s, x), self.hide(t.b, s, x))[0]
        return check.lam(t.kind[0], self.hide(t.a, s, x)) if t.tag == "F" and t.a.loose <= 1 and self.rnd.random() < 0.9 else t

    # -- steps

    def rule(self):
        r = self.rnd
        rule = r.choice("as as im mp mp mp ge ge sp sp sp rf rw rw rw rw ab ab ri li ax df df".split())
        h = r.choice(self.steps[-40:]) if self.steps else None
        if rule == "as":
            return f"as {self.some('bool', 3)}"
        if rule == "rf":
            return f"rf {self.some(r.choice(KINDS), 3)}"
        if rule == "ri":
            a = self.some("num", 3)
            return f"ri {a} " + r.choice([f"(* 2 1/2 {a})", f"(+ (* 1/3 {a}) (* {a} 2/3))", f"(- (^ (+ {a} a1) 2) (* a1 (+ a1 (* 2 {a}))) (* {a} (- {a} 1)))"
                                          if a != "a1" else f"(- (- {a}))", f"(+ {a} (* 0 {self.some('num', 2)}))"])
        if rule == "li":
            return "li " + r.choice(["1", "7", "3/4"])
        if rule == "ax":
            return "ax " + r.choice(AXIOMS)
        if rule == "df":
            return "df " + r.choice(WORDS)
        if h is None:
            return "rf 0"
        says = self.reader.names[h][1].says
        if rule == "im":
            hyps = sorted((self.text(p) for p in self.reader.names[h][1].hyps))
            return f"im {r.choice(hyps) if hyps and r.random() < 0.9 else self.some('bool', 2)} {h}"
        if rule in ("ge", "ab"):
            free = sorted(x.a for x in says.free) or ["a0"]
            return f"{rule} {r.choice(free)} {h}"
        if rule == "sp":
            w, things = check.core(says)
            return f"sp {h} {self.some(things[0].kind[0], 3)}" if w == "all" else "rf 1"
        if rule == "mp":
            for g in r.sample(self.steps, len(self.steps)):
                w, things = check.core(self.reader.names[g][1].says)
                if w == "=>":
                    for k in self.steps:
                        if self.reader.names[k][1].says is things[0]:
                            return f"mp {g} {k}"
                    if r.random() < 0.5:
                        return f"as {self.text(things[0])}"
            return "rf 1"
        for e in r.sample(self.steps, len(self.steps)):
            w, things = check.core(self.reader.names[e][1].says)
            if w == "=" and things[0].kind in self.letters:
                s = things[0]
                names = [x for x in self.letters[s.kind] if all(x != y.a for y in says.free)]
                if names:
                    x = check.letter(names[0], s.kind)
                    p = self.hide(says, s, x)
                    if x in p.free or r.random() < 0.03:
                        return f"rw {self.text(check.fun(x, p))} {e} {h}"
        return "rf 1"

    def play(self, n):
        while len(self.steps) < n:
            try:
                name, line = f"s{len(self.steps)}", self.rule()
            except (KeyError, check.Fault):
                continue
            size = self.reader.work
            if len(line) < 1500 and self.add(f"{name} {line}") and self.reader.work - size < 5000:
                self.steps.append(name)
        for s in self.steps[-10:]:
            self.add(f"show {s}")
        self.lines.append("end")
        return "\n".join(self.lines) + "\n"


def main():
    seed, steps, folder, many = int(sys.argv[1]), int(sys.argv[2]), pathlib.Path(sys.argv[3]), int(sys.argv[4])
    base = check.base()
    for n in range(seed, seed + many):
        text = Wild(n, base).play(steps)
        folder.joinpath(f"wild{n}.proof").write_text(text)
    print(f"{many} files with {steps} steps each")


if __name__ == "__main__":
    check.deep(main)
