"""Quod as it is asked by the frame: one process for many questions, or the answer page."""
import json, os, subprocess
from .drivers import Failed, Missing, Pipe, setting
from .names import WRITE
from .values import Call, read, Unreadable

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..', '..'))

class Answer:
    """text: the result; grade; reading: how the question was understood; words: what was said instead of or beside a result."""
    def __init__(self, text=None, grade='none', reading='', words='', decimal=None, conditions=(), notes=(), crash=False, lines=()):
        self.text, self.grade, self.reading, self.words, self.decimal = text, grade or 'none', reading, words or '', decimal
        self.conditions, self.notes, self.crash, self.lines = list(conditions), list(notes), crash, list(lines)

    def refused(self):
        """Why this is no answer, or None."""
        if self.text is None:
            return self.words or 'no result'
        if self.text == self.reading and self.grade == 'none':
            return 'the question came back as it was'
        try:
            asked, got = read(self.reading), read(self.text)
        except Unreadable:
            return None
        if isinstance(asked, Call) and asked.head not in WRITE['sympy'] and asked.head not in ('Plus', 'Times', 'Power', 'Interval', 'Piecewise') and holds(got, asked.head):
            return f'{asked.head} came back unevaluated'
        return None

def holds(v, head):
    if isinstance(v, list):
        return any(holds(e, head) for e in v)
    return isinstance(v, Call) and (v.head == head or any(holds(a, head) for a in v.args))

class Quod:
    def __init__(self, program=None, today='2026-12-31'):
        self.program = program or setting('quod', *(os.path.join(ROOT, 'target', d, 'quod') for d in ('release', 'debug')))
        if not self.program:
            raise SystemExit('Quod was not found: set JUDGES_QUOD, or "quod" in tests/judges/local.json')
        self.today, self.pipe = today, None

    def ask(self, text, page=False, timeout=30):
        return self.page(text, timeout) if page else self.batch(text, timeout)

    def batch(self, text, timeout):
        """One line of `quod --batch`. Each line stands for itself: nothing that one defines is known to the next."""
        if '\n' in text or not text.strip():
            raise ValueError('a question for --batch is one line; use page=True')
        if self.pipe is None:
            self.pipe = Pipe([self.program, '--batch', '--today', self.today])
        got = []
        def end(line):
            got.append(line)
            return line.startswith('{"ok"')
        try:
            self.pipe.ask(text, end, timeout)
        except Failed as e:
            return Answer(words=str(e), crash='stopped' in str(e))
        a = json.loads(got[-1])
        if not a['ok']:
            return Answer(words=str(a.get('error') or a.get('words')))
        r = a['result']
        return Answer(r and r['text'], a['grade'], (a.get('input') or {}).get('text', ''), a.get('words'), (a.get('decimal') or {}).get('text'),
                      [c['text'] for c in a['conditions']], a['notes'])

    def page(self, text, timeout):
        """The answer page, `quod ask --json`, with the question on the command line."""
        try:
            p = subprocess.run(['nice', '-n', '10', self.program, 'ask', '--json', '--today', self.today, text], capture_output=True, text=True, timeout=timeout)
        except subprocess.TimeoutExpired:
            return Answer(words=f'no answer within {timeout} s')
        try:
            a = json.loads(p.stdout)
        except json.JSONDecodeError:
            return Answer(words='the page stopped: ' + p.stderr[-200:], crash=True)
        how, r = a['reading'], a['answer']
        notes = how['conventions'] + [f'read "{c["from"]}" as "{c["to"]}"' for c in how['corrected']] + [n for c in a['cards'] if c['kind'] == 'notes' for n in c['notes'] if isinstance(n, str)]
        if not r:
            return Answer(words=(a['problem'] or {}).get('message') or 'no answer on the page', reading=how['text'], notes=notes)
        lines = [s['text'] for s in r['lines']]
        return Answer(r['value'] or (lines[0] if lines else None), r['grade'], how['text'], r.get('reason'), r['decimal'], [c['text'] for c in r['conditions']], notes, lines=lines)

    def close(self):
        if self.pipe:
            self.pipe.close()
            self.pipe = None
