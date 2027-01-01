"""The judges. Each is a program of its own that is started once and asked many times.

A field writes `gp('intnum(x=0,1,exp(-x^2))')` and gets a `Judge`: nothing runs before run.py asks.
Every judge takes
    digits    how many digits of its decimals are trusted (the default stands in DIGITS)
    setup     code that runs before the expression
    post      a function that is given the value and returns another one
    timeout   in seconds
"""
import json, os, queue, re, shutil, signal, subprocess, tempfile, threading
from fractions import Fraction as Q
from .values import Call, Num, Sym, Unreadable, read, value

HERE = os.path.dirname(os.path.abspath(__file__))
LOCAL = os.path.join(os.path.dirname(HERE), 'local.json')

def setting(name, *otherwise):
    """A path: from the environment (JUDGES_QUOD, JUDGES_PYTHON, JUDGES_SYMPY), from local.json, or the first that is there."""
    here = json.load(open(LOCAL)) if os.path.exists(LOCAL) else {}
    for p in (os.environ.get('JUDGES_' + name.upper()), here.get(name), *otherwise):
        if p and shutil.which(p):
            return shutil.which(p)
    return None

class Missing(Exception):
    """This judge is not installed."""

class Failed(Exception):
    """The judge has no answer: an error, a refusal, or it took too long."""

class Pipe:
    """A program that is kept open. `ask` writes lines and reads until the sign for the end."""
    def __init__(self, command, start='', env=None):
        self.command, self.start, self.env, self.p = command, start, env, None

    def open(self):
        self.p = subprocess.Popen(['nice', '-n', '10', *self.command], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                  text=True, encoding='utf-8', errors='replace', bufsize=1, start_new_session=True, env={**os.environ, 'OMP_NUM_THREADS': '1', 'OPENBLAS_NUM_THREADS': '1', **(self.env or {})})
        lines = self.lines = queue.Queue()
        def pump(out=self.p.stdout):
            for line in out:
                lines.put(line.rstrip('\n'))
            lines.put(None)
        threading.Thread(target=pump, daemon=True).start()
        if self.start:
            self.p.stdin.write(self.start + '\n')

    def close(self):
        if self.p:
            try:
                os.killpg(self.p.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            self.p.wait()
            for f in (self.p.stdin, self.p.stdout):
                try:
                    f.close()
                except OSError:
                    pass
            self.p = None

    def ask(self, text, end, timeout, asks=None):
        """The lines up to one for which end(line) is true. Afterwards, whatever happened, the next question finds a working program."""
        if self.p is None or self.p.poll() is not None:
            self.close()
            self.open()
            timeout += 60  # some take long to start when the machine is busy
        try:
            self.p.stdin.write(text + '\n')
            self.p.stdin.flush()
        except OSError:
            self.close()
            raise Failed('the judge stopped')
        got = []
        while True:
            try:
                line = self.lines.get(timeout=timeout)
            except queue.Empty:
                self.close()
                raise Failed(f'no answer within {timeout} s')
            if line is None:
                self.close()
                raise Failed('the judge stopped: ' + ' '.join(got[-3:])[:200])
            if end(line):
                return got
            got.append(line)
            if asks and asks(line):
                self.close()
                raise Failed('the judge asks back: ' + line[:200])

PIPES = {}

def pipe(name, command, start='', env=None):
    if name not in PIPES:
        PIPES[name] = Pipe(command, start, env)
    return PIPES[name]

def close_all():
    for p in PIPES.values():
        p.close()
    PIPES.clear()

def need(program):
    p = shutil.which(program)
    if not p:
        raise Missing(program)
    return p

def after(lines, sign='@V ', error='@E '):
    """The text behind the last sign, with everything that follows it."""
    text = '\n'.join(lines)
    if '\n' + error in '\n' + text:
        raise Failed(re.sub(r'\s+', ' ', ('\n' + text).split('\n' + error)[1]).strip()[:300])
    parts = ('\n' + text).split('\n' + sign)
    if len(parts) < 2:
        raise Failed(re.sub(r'\s+', ' ', text).strip()[-300:] or 'nothing was returned')
    return parts[-1].strip()

def one_line(code):
    return ' '.join(code.split('\n'))

def run_gp(code, setup, timeout, **_):
    p = pipe('gp', [need('gp'), '-q', '-f', '-s', '256M'], 'default(breakloop,0);default(colors,"no");default(linewrap,0);default(realprecision,100);default(format,"g0.98");')
    text = after(p.ask(f'{one_line(setup)}\niferr(print("\\n@V ",{one_line(code)}),judgeerr,print("\\n@E ",judgeerr));\nprint("\\n@Z")', lambda s: s == '@Z', timeout))
    return read(text, 'gp')

def run_maxima(code, setup, timeout, **_):
    p = pipe('maxima', [need('maxima'), '--very-quiet'], 'linel:1000000$ display2d:false$ fpprec:100$ ratprint:false$ stringdisp:false$')
    lines = p.ask(f'{one_line(setup)}{"$" if setup.strip() and setup.strip()[-1] not in "$;" else ""}\nprint(concat("@V ",string({one_line(code)})))$\nprint("@Z")$', lambda s: s.strip() == '@Z', timeout, lambda s: re.match(r'\s*(Is|Acceptable answers)\b', s) is not None)
    return read(after([s.strip() for s in lines]), 'maxima')

def run_gap(code, setup, timeout, **_):
    p = pipe('gap', [need('gap'), '-q', '-b', '-x', '4096'], 'BreakOnError:=false;; SetPrintFormattingStatus("*stdout*",false);;')
    lines = p.ask(f'{one_line(setup)}{";;" if setup.strip() and not setup.strip().endswith(";") else ""}\nPrint("\\n@V ",{one_line(code)},"\\n");\nPrint("\\n@Z\\n");', lambda s: s == '@Z', timeout)
    text = after(lines).replace('\\\n', '')
    try:
        return read(text, 'gap')
    except Unreadable:
        return text  # GAP prints a text without its quotes

def by_line(name, command, dialect):
    def run(code, setup, timeout, matrix=False, **_):
        p = pipe(name, command())
        pack = lambda s: s.strip('\n').replace('\n', '\x1e')  # noqa: E731
        ask = f'{int(not matrix)}\x1d{pack(setup)}\x1d{pack(code)}\n' if name == 'octave' else f'{pack(setup)}\x1d{pack(code)}'
        text = after(p.ask(ask, lambda s: s == '@Z', timeout))
        if text == '@0':
            raise Failed('NULL')
        return read(text, dialect)
    return run

run_octave = by_line('octave', lambda: [need('octave-cli'), '--quiet', '--no-init-file', '--no-history', os.path.join(HERE, 'workers', 'octave.m')], 'octave')
run_r = by_line('r', lambda: [need('Rscript'), '--vanilla', os.path.join(HERE, 'workers', 'r.R')], 'r')

def unpack(v, dialect):
    k = v[0]
    if k == '0':
        return None
    if k == 'n':
        return Num(Q(v[1]))
    if k == 'd':
        return read(v[1], 'sympy')
    if k == 'b':
        return Num(Q(v[1]), 0, Q(v[2]))
    if k == 'c':
        a, b = unpack(v[1], dialect), unpack(v[2], dialect)
        if not (isinstance(a, Num) and isinstance(b, Num)):
            return Sym('Indeterminate')
        return Num(a.re, b.re, a.ere, b.ere, a.dec or b.dec, max(a.ulp, b.ulp))
    if k == 'l':
        return [unpack(e, dialect) for e in v[1]]
    return read(v[1], dialect) if k == 'x' else v[1]

def worker(name, which, **ask):
    timeout = ask.pop('timeout')
    program = setting(which, *(() if which == 'quod' else ('python3',)))
    if not program:
        raise Missing(which)
    p = pipe(name, [program, '-u', os.path.join(HERE, 'workers', 'py.py')])
    lines = []
    def end(s):
        lines.append(s)
        return s.startswith(('["ok"', '["no"'))
    p.ask(json.dumps(ask), end, timeout)
    ok, got = json.loads(lines[-1])
    if ok == 'no':
        if got.startswith('missing ') or 'No module named' in got:
            raise Missing(got)
        raise Failed(got)
    return got

def run_python(code, setup, timeout, **_):
    return unpack(worker('python', 'python', need='np', code=(setup + '\n' if setup else '') + code.strip(), timeout=timeout), 'python')

def run_sympy(code, setup, timeout, **_):
    return unpack(worker('sympy', 'sympy', need='sympy', code=(setup + '\n' if setup else '') + code.strip(), timeout=timeout), 'sympy')

def evaluate(tree, envs, timeout=30):
    """A formula at several points, by mpmath: a Num with its error, a truth, a name such as Infinity, or None for each point."""
    def pack(v):
        if isinstance(v, bool):
            return ['t', v]
        if isinstance(v, Num):
            return ['n', str(v.re), str(v.im)]
        if isinstance(v, Sym):
            return ['s', v.name]
        if isinstance(v, Call):
            return ['c', v.head, [pack(a) for a in v.args]]
        if isinstance(v, list):
            return ['l', [pack(a) for a in v]]
        return ['x', str(v)]
    try:
        got = worker('evaluate', 'sympy', need='mp', eval=pack(tree), env=[{k: str(v) for k, v in e.items()} for e in envs], timeout=timeout)
    except Failed as e:
        raise Unreadable(f'not evaluated: {e}')
    return [unpack(v, 'sympy') for v in got]

def once(command, text, timeout):
    try:
        p = subprocess.run(['nice', '-n', '10', *command], input=text, capture_output=True, text=True, timeout=timeout)
    except subprocess.TimeoutExpired:
        raise Failed(f'no answer within {timeout} s')
    return p.stdout + p.stderr

def run_units(code, setup, timeout, **_):
    have, _, want = code.partition(' -> ')
    out = once([need('units'), '-t', '-o', '%.17g', *setup.split(), have.strip(), *([want.strip()] if want else [])], '', timeout).strip()
    try:
        v = float(out)
    except ValueError:
        raise Failed(out.replace('\n', ' ')[:200])
    return value(v)

def run_z3(code, setup, timeout, **_):
    p = pipe('z3', [need('z3'), '-in'])
    text = '\n'.join(p.ask(f'(reset)\n{one_line(setup)}\n{one_line(code)}\n(echo "@Z")', lambda s: s == '@Z', timeout))
    if '(error' in text:
        raise Failed(text[:300])
    tokens, at = re.findall(r'[()]|[^\s()]+', text), 0
    def sexp():
        nonlocal at
        t = tokens[at]
        at += 1
        if t != '(':
            return {'sat': True, 'unsat': False, 'true': True, 'false': False}.get(t, t)
        out = []
        while tokens[at] != ')':
            out.append(sexp())
        at += 1
        return out
    def number(e):
        if isinstance(e, str):
            if re.fullmatch(r'\d+(\.\d+)?', e):
                return Q(e)
            raise Unreadable(f'z3 says {e}')
        if isinstance(e, bool):
            return e
        a = [number(v) for v in e[1:]]
        if e[0] == '-':
            return -a[0] if len(a) == 1 else a[0] - a[1]
        if e[0] == '/':
            return a[0] / a[1]
        raise Unreadable(f'z3 says {e}')
    out = []
    while at < len(tokens):
        e = sexp()
        if e == 'unknown':
            raise Failed('unknown')
        out.append(e if isinstance(e, bool) else [number(pair[1]) for pair in e])
    if not out:
        raise Failed('nothing was returned')
    return value(out[0] if len(out) == 1 else out)

def run_glpsol(code, setup, timeout, want='objective', exact=False, **_):
    with tempfile.TemporaryDirectory() as d:
        model, sol = os.path.join(d, 'm.mod'), os.path.join(d, 'sol')
        with open(model, 'w') as f:
            f.write(setup + '\n' + code + '\n')
        said = once([need('glpsol'), *(['--exact'] if exact else []), '--math', model, '-w', sol], '', timeout)
        if re.search(r'NO PRIMAL FEASIBLE|NO (PRIMAL|INTEGER) FEASIBLE|NO FEASIBLE', said):
            return 'infeasible'
        if re.search(r'UNBOUNDED|NO DUAL FEASIBLE', said):
            return 'unbounded'
        if not os.path.exists(sol):
            raise Failed(re.sub(r'\s+', ' ', said)[-300:])
        rows = [line.split() for line in open(sol)]
    head = next(r for r in rows if r[0] == 's')
    if (head[1], head[4]) not in (('bas', 'f'), ('mip', 'o')):
        return {'n': 'infeasible', 'i': 'infeasible', 'u': 'unbounded'}.get(head[4], 'undecided')
    if want == 'objective':
        return value(float(head[-1]))
    return [value(float(r[3 if head[1] == 'bas' else 2])) for r in rows if r[0] == 'j']

RUN = {'gp': run_gp, 'maxima': run_maxima, 'gap': run_gap, 'octave': run_octave, 'R': run_r, 'python': run_python, 'sympy': run_sympy, 'units': run_units, 'z3': run_z3, 'glpsol': run_glpsol}
# What is trusted of a decimal. gp and mpmath work with 100 digits here, the others with machine numbers.
DIGITS = {'gp': 55, 'maxima': 10, 'gap': 10, 'octave': 10, 'R': 10, 'python': 10, 'sympy': 55, 'units': 11, 'z3': 10, 'glpsol': 8, 'constant': 15}

class Judge:
    def __init__(self, name, code, setup='', digits=None, post=None, timeout=20, **more):
        self.name, self.code, self.setup, self.post, self.timeout, self.more = name, code, setup, post, timeout, more
        self.digits = DIGITS[name] if digits is None else digits

    def run(self):
        """The value. Raises Missing, Failed or Unreadable."""
        v = self.code if self.name == 'constant' else RUN[self.name](self.code, self.setup, self.timeout, **self.more)
        if v is None:
            raise Failed('no answer')
        if self.post:
            v = value(self.post(v))
        return v

def judge(name, about):
    def make(code, setup='', digits=None, post=None, timeout=20, **more):
        return Judge(name, code, setup, digits, post, timeout, **more)
    make.__name__, make.__doc__ = name, about
    return make

gp = judge('gp', 'PARI/GP, 100 digits. One expression; several steps as (a=1; b=2; a+b).')
maxima = judge('maxima', 'Maxima. One expression.')
gap = judge('gap', 'GAP. One expression.')
octave = judge('octave', 'Octave. One expression; `setup` for statements and "pkg load signal". A row or column is a flat list unless matrix=True.')
R = judge('R', 'R. Several lines are allowed, the last one is the value.')
python = judge('python', 'Python with np, scipy, nx, flint, pint, pd. Several lines are allowed, the last one is the value.')
sympy = judge('sympy', 'Python with everything of SymPy, and mpmath as mp with 100 digits. x, y, z, t, n, k are symbols.')
units = judge('units', 'GNU units: "5 km -> mile".')
z3 = judge('z3', 'Z3: SMT-LIB text. (check-sat) gives true or false; with (get-value (a b)) after it {true, {a, b}}.')
glpsol = judge('glpsol', 'GLPK: a MathProg model. want="objective" or "columns"; "infeasible" and "unbounded" are texts.')

def constant(x, digits=None, post=None):
    """A truth that is known because the case was built from it, such as the roots a polynomial was made of."""
    return Judge('constant', value(x), digits=digits, post=post)
