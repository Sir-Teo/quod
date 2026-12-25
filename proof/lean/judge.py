#!/usr/bin/env python3
"""Lean 4 as a judge over proof files: every step becomes a theorem of its own, not only the last sentence.

    python3 -I judge.py --lean PATH/bin/lean FILE...        judges the files (exit 0 if Lean accepts all of them)
    python3 -I judge.py --print FILE                        shows the Lean text of one file

Lean is a tool for tests here, without Mathlib. It is no part of Quod, and nobody needs it to check a file. The reading is done by
second/check.py; the words, axioms and rules are in Quod.lean. A file that check.py refuses is not given to Lean.
"""
import argparse
import math
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "second"))
import check  # noqa: E402

ALLOWED = {"propext", "Classical.choice", "Quot.sound", "Quod.R", "Quod.reals"}
PLAIN = {"~": "Quod.not", "&": "Quod.and", "|": "Quod.or", "False": "Quod.False", "^": "Quod.pow", "inv": "Quod.inv", "i": "Quod.i",
         "Pos": "Quod.Pos", "Real": "Quod.Real", "Nat": "Quod.Nat", "<": "Quod.lt", "<=": "Quod.le"}
C = "Quod.C"


def kind(k):
    return {"num": C, "bool": "Prop"}[k] if isinstance(k, str) else f"({kind(k[0])} → {kind(k[1])})"


def natural(t):
    return t.tag == "N" and t.b == 1 and 0 <= t.a <= 1000


class Translate:
    def __init__(self, reader):
        self.r, self.out, self.done = reader, [], {}
        self.names = reader.names
        self.order = {n: i for i, (what, n) in enumerate(self.names.values()) if what in ("letter", "word")}
        self.blind = {name: self.words(reader.defs[name][1]) for name in self.names if name in reader.defs}

    def words(self, t):
        """The words without a meaning that t speaks of, also through a `def`. For Lean they are letters."""
        out = set()
        for w in t.words:
            out |= self.blind[w] if w in self.r.defs else {self.names[w][1]}
        return out

    def open_in(self, *ts):
        return set().union(*(t.free | self.words(t) for t in ts))

    def name(self, x):
        return "x_" + x.a

    def binders(self, xs):
        return "".join(f" ({self.name(x)} : {kind(x.kind)})" for x in self.sorted(xs))

    def sorted(self, xs):
        return sorted(xs, key=self.order.get)

    # -- expressions

    def text(self, t, around=()):
        """`around`: the names of the bound places, the innermost first."""
        def go(u):
            return self.text(u, around)
        if t.tag == "B":
            return around[t.a]
        if t.tag == "L":
            return self.name(t)
        if t.tag == "N":
            return f"(Quod.int ({t.a}))" if t.b == 1 else f"(Quod.frac ({t.a}) {t.b})"
        if t.tag == "F":
            b = f"b{len(around)}"
            return f"(fun ({b} : {kind(t.kind[0])}) => {self.text(t.a, (b, *around))})"
        w, things = check.core(t)
        if w == "=>":
            return f"({go(things[0])} → {go(things[1])})"
        if w in ("=", "+", "*"):
            return f"({go(things[0])} {w} {go(things[1])})"
        if w == "all":
            f, b = things[0], f"b{len(around)}"
            body = self.text(f.a, (b, *around)) if f.tag == "F" else f"{go(f)} {b}"
            return f"(∀ ({b} : {kind(f.kind[0])}), {body})"
        if t.tag == "A":
            return f"({go(t.a)} {go(t.b)})"
        if t.words:
            return f"(w_{t.a}{self.given(self.blind[t.a])})" if t.a in self.r.defs else self.name(t)
        if t.a == "=>":
            return "(fun p q : Prop => p → q)"
        if t.a in ("+", "*"):
            return f"(fun x y : {C} => x {t.a} y)"
        if t.a == "=":
            return f"(fun x y : {kind(t.kind[0])} => x = y)"
        if t.a == "all":
            return f"(fun A : {kind(t.kind[0])} => ∀ u, A u)"
        if t.a in ("some", "the"):
            return f"(@Quod.{t.a} {kind(t.kind[0][0])}{' _' if t.a == 'the' else ''})"
        return PLAIN[t.a]

    def given(self, xs):
        return "".join(" " + self.name(x) for x in self.sorted(xs))

    # -- steps

    def hyps(self, step):
        return sorted(step.hyps, key=lambda p: self.r.supposed[p][0])

    def call(self, step):
        name, needs = self.done[step]
        return f"({name}{self.given(needs)}{''.join(f' h{self.r.supposed[p][0]}' for p in self.hyps(step))})"

    def step(self, name, s):
        if s in self.done:
            return
        rule, *parts = s.how
        for n, p in enumerate(parts):
            if isinstance(p, check.Step):
                self.step(f"{name}_{n}", p)
        needs = self.open_in(s.says).union(*(self.done[p][1] if isinstance(p, check.Step) else self.open_in(p)
                                             for p in parts if not isinstance(p, str)))
        if rule in ("ge", "ab"):
            needs -= {parts[0]}
        proof = getattr(self, "by_" + rule)(name, s, *parts)
        given = "".join(f" (h{self.r.supposed[p][0]} : {self.text(p)})" for p in self.hyps(s))
        self.out.append(f"theorem {name}{self.binders(needs)}{given} : {self.text(s.says)} := {proof}")
        self.done[s] = name, needs

    def by_as(self, _, s):
        return f"h{self.r.supposed[s.says][0]}"

    def by_im(self, _, s, p, h):
        # what is supposed here only for nothing has no place among the suppositions of the file
        place = f"h{self.r.supposed[p][0]}" if p in h.hyps else "_"
        return f"fun ({place} : {self.text(p)}) => {self.call(h)}"

    def by_mp(self, _, s, h, k):
        return f"{self.call(h)} {self.call(k)}"

    def by_ge(self, _, s, x, h):
        return f"fun ({self.name(x)} : {kind(x.kind)}) => {self.call(h)}"

    def by_sp(self, _, s, h, t):
        return f"{self.call(h)} {self.text(t)}"

    def by_rf(self, _, s):
        return "rfl"

    def by_rw(self, _, s, p, e, h):
        return f"Quod.rw_ {self.text(p)} {self.call(e)} {self.call(h)}"

    def by_ab(self, _, s, x, h):
        return f"Quod.ab_ (fun ({self.name(x)} : {kind(x.kind)}) => {self.call(h)})"

    def by_li(self, _, s, q):
        return f"Quod.li_int {q.a - 1}" if q.b == 1 else f"Quod.li_frac {q.a - 1} {q.b - 1}"

    def by_ax(self, _, s, name):
        return f"Quod.ax_{name}"

    def by_df(self, _, s, name):
        return "rfl"

    def by_ri(self, name, _, s, t):
        """Multiplying out is a theorem about any numbers in place of the atoms. A power and 1/q are atoms with a property."""
        atoms, given, proofs, seen = [], [], [], {}

        def atom(key, value, says=None, proof=None):
            if key not in seen:
                seen[key] = f"a{len(atoms)}"
                atoms.append(value)
                if says:
                    given.append(says.format(seen[key]))
                    proofs.append(proof)
            return seen[key]

        def go(u):
            w, things = check.core(u)
            if u.tag == "N" and u.b == 1:
                return f"({u.a} : {C})"
            if u.tag == "N":
                return f"(({u.a} : {C}) * {atom(u.b, f'(Quod.inv (Quod.int {u.b}))', f'({u.b} : {C}) * {{}} = 1', f'(Quod.unit_ {u.b - 1})')})"
            if w in ("+", "*"):
                return f"({go(things[0])} {w} {go(things[1])})"
            if w == "^" and natural(things[1]):
                n = things[1].a
                return atom(u, self.text(u), f"{{}} = {go(things[0])} ^ ({n} : Nat)", f"(Quod.pow_int _ {n})")
            return atom(u, self.text(u))
        left, right = go(s), go(t)
        binders = f" ({' '.join(f'a{i}' for i in range(len(atoms)))} : {C})" if atoms else ""
        # several fractions: each is so many times the one below their common denominator
        parts = [(i, k) for i, k in enumerate(given) if k.endswith(" = 1")]
        first = ""
        if len(parts) > 1:
            of = {i: int(k[1:].split(" ")[0]) for i, k in parts}
            whole = math.lcm(*of.values())
            given.append(f"({whole} : {C}) * d = 1")
            proofs.append(f"(Quod.unit_ {whole - 1})")
            binders += f" (d : {C})"
            atoms.append(f"(Quod.inv (Quod.int {whole}))")
            first = "".join(f"have e{i} : {k.split('* ')[1].split(' ')[0]} = ({whole // of[i]} : {C}) * d := Quod.part_ g{i} g{len(given) - 1} (by grind); " for i, k in parts)
            first += f"clear {' '.join(f'g{i}' for i, _ in parts)}; "
        self.out.append(f"theorem {name}_out{binders}{''.join(f' (g{i} : {g})' for i, g in enumerate(given))} : {left} = {right} := by {first}subst_vars; grind")
        return " ".join([f"{name}_out", *atoms, *proofs])

    # -- the file

    def file(self):
        n = 0
        for name, (what, value) in self.names.items():
            if what == "word" and name in self.r.defs:
                self.out.append(f"noncomputable def w_{name}{self.binders(self.blind[name])} : {kind(value.kind)} := {self.text(self.r.defs[name][1])}")
            elif what == "step":
                self.step("s_" + name, value)
        for c in self.r.results:
            n += 1
            ifs, inside = self.hyps(c), self.open_in(c.says, *c.hyps)
            whole = " → ".join(self.text(p) for p in (*ifs, c.says))
            spare = " ".join(self.name(x) if x in inside else "Classical.ofNonempty" for x in self.sorted(self.done[c][1]))
            self.out.append(f"theorem shown_{n}{self.binders(inside)} : {whole} := {self.done[c][0]} {spare}")
            self.out.append(f"#print axioms shown_{n}")
        return "\n".join(self.out)


def run(files, lean, only_print):
    start, texts, refused = check.base(), [], []
    for path in files:
        accepted, said, reader = check.check(pathlib.Path(path).read_bytes(), start)
        if accepted:
            texts.append((path, len(reader.results), sum(what == "step" for what, _ in reader.names.values()), Translate(reader).file()))
        else:
            refused.append((path, said))
    if only_print:
        print("import Quod\n" + "\n".join(t[-1] for t in texts))
        return 0
    good, steps, lean = 0, 0, os.path.abspath(shutil.which(lean) or lean)
    with tempfile.TemporaryDirectory() as d:
        env = {**os.environ, "LEAN_PATH": d}

        def judge(text, *more):
            pathlib.Path(d, "File.lean").write_text(text, encoding="utf-8")
            r = subprocess.run([lean, "-j2", *more, "File.lean"], cwd=d, env=env, capture_output=True, text=True)
            return r.returncode, r.stdout + r.stderr
        head = (HERE / "Quod.lean").read_text(encoding="utf-8")
        code, said = judge(head, "-o", "Quod.olean")
        if code or "error" in said or "sorry" in said:
            raise SystemExit("Quod.lean is refused:\n" + said)
        print(subprocess.run([lean, "--version"], capture_output=True, text=True).stdout.strip())
        for path, shown, n, text in texts:
            code, said = judge("import Quod\n" + text)
            rests = re.findall(r"depends on axioms: \[([^\]]*)\]", said)
            strange = {a.strip() for r in rests for a in r.split(",")} - ALLOWED
            ok = code == 0 and not strange and len(rests) + said.count("does not depend on any axioms") == shown
            good, steps = good + ok, steps + n
            print(f"{'accepted' if ok else 'REFUSED '}  {n:5} steps  {path}" + ("" if ok else "\n" + said[:3000]), flush=True)
    for path, said in refused:
        print(f"not given to Lean: {path}: {said.strip()}")
    print(f"{good} of {len(texts)} files accepted by Lean, {steps} steps")
    return 0 if good == len(files) else 1


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--lean", default="lean")
    p.add_argument("--print", action="store_true")
    p.add_argument("files", nargs="+")
    a = p.parse_args()
    return check.deep(lambda: run(a.files, a.lean, a.print))


if __name__ == "__main__":
    sys.exit(main())
