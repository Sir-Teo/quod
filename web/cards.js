// The parts of an answer: formulas, marks, and one renderer for each kind of card of docs/ASK.md. The page and the notebook
// both use them. What differs between the two is in `host`:
//   ask(text, query)  a link or a button that asks another question       more(reply)  what to do with a picture that was moved
//   open(code)        opens code in a notebook, or null                   say(text)    tells it to a screen reader
//   pull(msg), turn(msg), draw(msg)  promises of the engine's reply   width()      how much room there is
//   value(code)       a promise of what code gives, as text, or null while the engine is busy
//   wants()           are the steps to be open from the start?           rules         the way to the pages of the rules, or null
'use strict';
let knobs = 0; // the notebook makes these cards twice, and an id stands on a page once
const QuodCards = host => {
const el = (tag, props = {}, ...kids) => {
  const n = Object.assign(document.createElement(tag), props);
  n.append(...kids.flat().filter(k => k != null && k !== ''));
  return n;
};
// ---------- words and formulas ----------
// MathML comes from our own engine, which escapes every name and string it prints.
const math = p => {
  const n = el('span', { className: 'm' });
  n.innerHTML = p.mathml;
  return n;
};
const NAMES = { Log: 'ln', ArcSin: 'arcsin', ArcCos: 'arccos', ArcTan: 'arctan', ArcSinh: 'arsinh', ArcCosh: 'arcosh', ArcTanh: 'artanh', Factorial: 'factorial' };
const call = (_, f, a) => {
  if (f === 'C') return `C_${a}`;
  if (f === 'Abs') return `|${a}|`;
  if (f === 'Sqrt') return /^[\w.π]+$/.test(a) ? `√${a}` : `√(${a})`;
  return `${NAMES[f] || (/^[A-Z][a-z]+$/.test(f) ? f.toLowerCase() : f)}(${a})`;
};
/** Text from the engine writes formulas as the language does: Sqrt[x], 2*Pi, 1.5*^-6. People write √x, 2π, 1.5 × 10 to the −6. */
function human(text) {
  let t = String(text).replace(/(\d)\*\^(-?\d+)/g, '$1 × 10^$2').replace(/\bPi\b/g, 'π').replace(/\b(Infinity|infinity)\b/g, '∞').replace(/\bE\^/g, 'e^')
    .replace(/\bDerivative\[([1-4])\]\[(\w+)\]/g, (_, n, f) => f + '′'.repeat(n)), before;
  do { before = t; t = t.replace(/\b([A-Za-z]\w*′*)\[([^[\]]*)\]/g, call); } while (t !== before);
  // Not after an exponent: a^2*Pi is a² · π, and a^2π would be read as another power
  t = t.replace(/ deg([CF])\b/g, ' °$1').replace(/(?<![A-Za-z_]\d*|\^-?[\d.]*)(\d)\*(?=[a-zA-Zπ√(])/g, '$1').replace(/ \* /g, ' × ').replace(/\*/g, '·')
    .replace(/<=/g, '≤').replace(/>=/g, '≥').replace(/!=/g, '≠').replace(/->/g, '→').replace(/==/g, '=')
    .replace(/ - /g, ' − ').replace(/(^|[\s(,=^[{/|])-(?=[\d.√π∞(|]|[a-z]\b)/g, '$1−');
  return t;
}
/** The same with powers and indices set as such. */
function prose(text, area) {
  const out = document.createDocumentFragment(), chem = area === 'chemistry';
  // There the signs are what somebody typed or is going to paste: a**b is no a··b
  if (['Program code', 'Programs with arrays', 'Texts', 'Rules at work, step by step'].includes(area)) { out.append(text); return out; }
  const t = human(text);
  const re = chem ? /\^(\d*[+−-]|\d+)|(?<=[A-Za-z)])(\d+)(?=[A-Z()+\s^.,·]|$)/g : /\^(\((?:[^()]|\([^()]*\))*\)|−?[\w.π]+(?:′|')?)|_(\w)\b/g;
  let at = 0;
  for (const m of t.matchAll(re)) {
    out.append(t.slice(at, m.index));
    if (m[1] != null) out.append(el('sup', {}, m[1].replace(/^\((.*)\)$/, '$1')));
    else out.append(el('sub', {}, m[2]));
    at = m.index + m[0].length;
  }
  out.append(t.slice(at));
  return out;
}
// A long number breaks over lines as text; as MathML it would run off the page
const piece = (p, area) => p.mathml && !/^-?\d[\d.]{20,}$/.test(p.text) ? math(p) : el('span', { className: area === 'Program code' ? 'qb-mono' : '' }, prose(p.text, area));
const inline = (p, area) => { const n = piece(p, area); n.querySelector('math')?.removeAttribute('display'); return n; };
/** Reasons come as phrases; on the page they are sentences. A single letter in front is a variable and stays small. */
const sentence = t => t ? (/^[a-z]{2}/.test(t) ? t[0].toUpperCase() + t.slice(1) : t) + (/[.!?…]$/.test(t) ? '' : '.') : '';

const GRADES = {
  proved: 'Proved', follows: 'Follows', exact: 'Exact', certified: 'Certified', checked: 'Checked', sourced: 'Sourced', derived: 'Derived from sources',
  estimate: 'Estimate', unverified: 'Not verified',
};
/** This stands below most answers with units, so it is short there, and says all of it when somebody asks. */
const because = r => !r.includes('no person has read over the formula') ? prose(sentence(r))
  : el('details', { className: 'why' }, el('summary', {}, 'Nobody has proofread the formula yet'), `${sentence(r)} So a mistake in the formula itself is possible.`);
const mark = g => GRADES[g] ? el('i', { className: `mark ${g}`, title: GRADES[g] }, el('span', { className: 'sr' }, GRADES[g])) : null;


// ---------- parts ----------
const copy = (label, text, name) => {
  if (!text) return null;
  const b = el('button', { type: 'button', textContent: label });
  if (name) b.setAttribute('aria-label', name);
  b.onclick = async () => {
    const face = [...b.childNodes];
    let ok = true;
    try { await navigator.clipboard.writeText(typeof text === 'function' ? text() : text); } catch { ok = false; }
    clearTimeout(b.late);
    b.face ??= face;
    b.textContent = ok ? 'Copied' : 'Not allowed here';
    host.say(b.textContent);
    b.late = setTimeout(() => { b.replaceChildren(...b.face); b.face = null; }, 1400);
  };
  return b;
};
const wide = (n, name) => {
  // A part that scrolls sideways must be reachable without a mouse
  const w = el('div', { className: 'wide' }, n);
  w.dataset.name = name;
  return w;
};
const reach = root => root.querySelectorAll('.wide, .drawing').forEach(w => {
  if (w.trim) { w.trim(); return; }
  if (w.matches('.eq > *')) { // a line of a working
    const over = () => w.scrollWidth > w.clientWidth + 1;
    w.style.fontSize = '';
    whole(w);
    if (over()) w.querySelectorAll('.m').forEach(broken);
    if (over()) w.style.fontSize = '16px';
  }
  const over = w.scrollWidth > w.clientWidth + 1, fade = w.onscroll = () => w.classList.toggle('over', w.scrollLeft + w.clientWidth < w.scrollWidth - 2);
  fade(); // the edge fades as long as there is more behind it
  if (over) { w.tabIndex = 0; w.setAttribute('role', 'group'); w.setAttribute('aria-label', w.dataset.name); } else for (const a of ['tabindex', 'role', 'aria-label']) w.removeAttribute(a);
});

/** A formula that is set small and still too wide goes on in the next line, before a sign or between two factors. MathML does
    not break by itself, so each piece is a formula of its own. `whole` puts it together again. */
function broken(m) {
  const math = m.querySelector('math');
  // A row in a row is only a group, unless brackets hold it together
  const flat = n => [...n.children].flatMap(c => c.nodeName.toLowerCase() === 'mrow' && !/^[([{|⌊⌈]/.test(c.textContent) ? flat(c) : c);
  const parts = [[]];
  for (const n of flat(math)) {
    const sign = n.nodeName.toLowerCase() === 'mo' && /^[+−±=≈≤≥<>∨∧]$/.test(n.textContent);
    if ((sign || n.nodeName.toLowerCase() === 'mspace') && parts.at(-1).length) parts.push([]);
    const copy = n.cloneNode(true);
    if (sign) copy.setAttribute('form', 'infix'); // at the beginning of a piece it would lose its room
    parts.at(-1).push(copy);
  }
  if (parts.length < 2) return;
  m.whole ??= math;
  m.classList.add('broken');
  m.replaceChildren(...parts.flatMap(p => { const n = math.cloneNode(false); n.removeAttribute('display'); n.setAttribute('displaystyle', 'true'); n.append(...p); return [n, ' ']; }));
}
const whole = root => root.querySelectorAll('.m.broken').forEach(m => { m.classList.remove('broken'); m.replaceChildren(m.whole); });

// ---------- the kinds of cards ----------
/** So many rows of a long table are shown at first; copying takes all of them. */
const MANY = 12;
const plainRows = rows => rows.map(r => r.join('\t')).join('\n');
const table = (head, rows, area) => {
  // The unit is said once, at the top
  head.forEach((h, k) => { if (h && rows.every(r => (r[k] || '').endsWith(` ${h}`))) rows = rows.map(r => r.map((c, i) => i === k ? c.slice(0, -h.length - 1) : c)); });
  const left = rows.length > MANY + 5 ? rows.length : 0, line = r => el('tr', {}, r.map((c, k) => el('td', { className: number[k] ? 'right' : '' }, prose(c, area))));
  const number = head.map((_, k) => rows.length > 0 && rows.every(r => /^([−-]?[\d.,]+%?|–)$/.test((r[k] || '').trim())));
  return el('table', {},
    head.some(Boolean) ? el('thead', {}, el('tr', {}, head.map((h, k) => el('th', { scope: 'col', className: number[k] ? 'right' : '' }, prose(h, area))))) : null,
    el('tbody', {}, (left ? rows.slice(0, MANY) : rows).map(line)),
    left ? el('tfoot', {}, el('tr', {}, el('td', { colSpan: head.length }, el('button', { type: 'button', onclick: e => {
      const t = e.target.closest('table'), at = t.tBodies[0].rows.length;
      t.tBodies[0].append(...rows.slice(MANY).map(line));
      t.tFoot.remove();
      t.tBodies[0].rows[at].tabIndex = -1;
      t.tBodies[0].rows[at].focus();
      host.say(`${left} rows`);
    } }, `Show all ${left} rows`)))) : null);
};
/** Each kind of card gives its tools and then its body. */
const CARDS = {
  plot: c => [[
    svgButton(c), c.scene.source ? copy('Code', c.scene.source, 'Copy the code of this picture') : null, /^Plot\[/.test(c.scene.source) ? host.open(c.scene.source) : null]],
  bars: () => [[]],
  steps(c) {
    const list = [], text = [];
    const walk = (s, deep) => {
      const say = s.say.map(x => typeof x === 'string' ? prose(x) : inline(x));
      list.push(el('li', { className: deep ? 'in' : '' }, el('div', {},
        el('p', { className: 'say' }, s.rule && host.rules ? el('a', { className: 'rule', href: `${host.rules}${s.rule}.html` }, say) : say, s.checked ? el('i', { className: 'mark proved', title: 'Checked on its own' }, el('span', { className: 'sr' }, 'Checked on its own')) : null),
        s.math ? el('div', { className: 'eq' }, wide(el('span', { className: 'leads' }, s.from ? [piece(s.from), el('span', { className: 'dim' }, '⇒')] : null, piece(s.math)), 'Formula')) : null)));
      text.push(`${'  '.repeat(deep)}${s.say.map(x => typeof x === 'string' ? x : x.text).join('')}${s.math ? `\n${'  '.repeat(deep + 1)}${s.from ? `${s.from.text}  =>  ` : ''}${s.math.text}` : ''}`);
      s.steps.forEach(x => walk(x, deep + 1));
    };
    c.steps.forEach(s => walk(s, 0));
    const ol = el('ol', { className: 'steps' }, list), next = el('button', { type: 'button' }), all = el('button', { type: 'button' });
    let open = 0;
    const set = n => {
      open = Math.min(n, list.length);
      list.forEach((l, k) => { l.hidden = k >= open; });
      ol.hidden = !open;
      next.hidden = open === list.length;
      next.textContent = open ? 'Next step' : 'Show the first step';
      all.textContent = open === list.length ? 'Hide the steps' : `Show all ${list.length} steps`;
      reach(ol);
    };
    next.onclick = () => { set(open + 1); if (next.hidden) all.focus(); host.say(`Step ${open} of ${list.length}: ${human(text[open - 1])}`); };
    all.onclick = () => { set(open === list.length ? 0 : list.length); host.say(open ? `All ${open} steps are shown` : 'The steps are hidden'); };
    // Two steps are short enough to be read at once, and somebody who asks for steps wants them
    const buttons = list.length > 2 ? el('div', { className: 'more-steps' }, next, all) : null;
    set(!buttons || host.wants() ? list.length : 0);
    return [[copy('Copy', text.join('\n'), 'Copy the steps as text')], ol, buttons];
  },
  rows: (c, area) => [
    [copy('Copy', plainRows(c.rows.map(r => [r.label, r.value.text])), `Copy ${c.title} as text`)],
    el('dl', { className: 'rows' }, c.rows.map(r => el('div', {},
      el('dt', {}, mark(r.grade), r.query ? host.ask(prose(r.label), r.query) : el('span', {}, prose(r.label))),
      el('dd', {}, wide(piece(r.value, area), r.label)))))],
  table: (c, area) => [[copy('Copy', plainRows([c.head, ...c.rows]), `Copy ${c.title} as text`)], wide(table(c.head, c.rows, area), c.title)],
  notes: (c, area) => [[], el('div', { className: 'notes' }, c.notes.map(n => el('p', {}, prose(sentence(n), area))))],
  links: c => [[], el('ul', { className: 'links' }, c.links.map(l => el('li', {}, host.ask(l.text, l.query))))],
  code: c => [[copy('Copy', c.code, 'Copy the code'), host.open(c.code)], el('pre', {}, c.code)],
  sources(c, area) {
    const by = new Map();
    for (const s of c.sources) { const k = s.source + s.url; if (!by.has(k)) by.set(k, []); by.get(k).push(s); }
    const said = v => prose(v.map(s => `${[s.claim, s.value].filter(Boolean).join(': ')}${s.valid ? ` (${s.valid})` : ''}`).filter(Boolean).join('; '), area);
    // A table of all elements has a claim for each of them: the first ones are shown, and the rest where somebody asks for it
    const claims = v => v.length < 9 ? el('p', { className: 'claims' }, said(v)) : el('div', { className: 'claims' }, said(v.slice(0, 5)), '; ', el('details', { className: 'why' }, el('summary', {}, `${v.length - 5} more`), said(v.slice(5))));
    return [[el('a', { href: 'credits.html' }, 'All sources')], el('div', { className: 'sources' }, [...by.values()].map(v => el('div', {},
      claims(v),
      el('p', {}, /^https?:/.test(v[0].url) ? el('a', { href: v[0].url, rel: 'noopener noreferrer' }, v[0].source) : v[0].source, `. ${v[0].licence ? sentence(v[0].licence) : ''}${v[0].retrieved ? ` Retrieved ${v[0].retrieved}.` : ''}`))))];
  },
  // The words of the checker stay as they are: nothing may stand between them and the reader
  files: c => [[copy('Copy', c.said, 'Copy what the checker says')], el('p', {}, 'This is what the checker read in the proof file, in its own words:'), wide(el('pre', { className: 'said' }, c.said.trim()), 'What the checker says'),
    el('ul', { className: 'links' }, c.files.map(f => el('li', {}, el('button', { type: 'button', textContent: `Save ${f.name}`, onclick: () => save(new Blob([f.text], { type: 'text/plain' }), f.name) }), ` ${f.about}`)))],
  working(c) {
    if (c.report.proof) return sheet(c.report);
    const STATUS = { follows: 'proved', checked: 'checked', conditional: 'estimate', 'cannot-tell': 'unverified', breaks: 'breaks' };
    const WORD = { given: 'Start', follows: 'Follows', checked: 'Tested', conditional: 'Holds under a condition', 'cannot-tell': 'Not settled', breaks: 'Does not follow' };
    return [[], el('ol', { className: 'working' }, c.report.lines.map(l => el('li', { className: l.status },
      el('span', { className: 'n' }, String(l.number)), STATUS[l.status] ? el('i', { className: `mark ${STATUS[l.status]}`, ariaHidden: 'true' }) : el('span'),
      el('div', {}, el('span', { className: 'src' }, l.source), l.checks.filter(k => k.status !== 'prose').map(k => el('p', {}, el('strong', {}, WORD[k.status] || ''), '. ', prose(k.why),
        k.when.length && k.status !== 'conditional' ? [' Holds when ', prose(k.when.join(' and ')), '.'] : null, k.caution ? [' ', prose(k.caution)] : null, k.slip ? [' ', prose(`${k.slip.name}: ${k.slip.note} ${k.slip.hint}`)] : null)))))),
    c.report.readings.length ? el('div', { className: 'notes dim' }, c.report.readings.map(r => el('p', {}, prose(sentence(r))))) : null];
  },
  'number-line': c => [[], numberLine(c.spans)],
  drawing: c => [[c.code ? host.open(c.code) : null], ...drawing(c)],
  // The engine wrote the markup and escaped what people wrote in it
  layout: c => {
    if (c.live && host.turn) return [[c.code ? host.open(c.code) : null], ...(c.live.cells ? cells : moving)(c)];
    const box = el('div', { className: 'layout', innerHTML: c.html });
    return [[c.code ? host.open(c.code) : null], wide(box, c.title), exercises(box)];
  },
};

// ---------- a proof, line by line ----------
/** What is said about each line of a proof. A hint and a way to begin change the sheet itself, where the page lets them. */
function sheet(r) {
  const MARK = { follows: 'proved', given: 'proved', breaks: 'breaks', 'cannot-tell': 'unverified', unread: 'unverified' };
  const go = host.sheet || host.ask;
  const line = l => el('li', { className: `${l.status} d${Math.min(l.depth, 4)}` },
    el('span', { className: 'n' }, String(l.number)), MARK[l.status] ? el('i', { className: `mark ${MARK[l.status]}`, ariaHidden: 'true' }) : el('span'),
    el('div', {}, el('span', { className: 'src' }, l.source),
      l.read ? el('p', {}, 'Read as ', prose(l.read)) : null,
      l.word || l.why ? el('p', {}, l.word ? el('strong', {}, l.word, '. ') : null, prose(l.why ? sentence(l.why) : '')) : null,
      l.how.length ? el('details', {}, el('summary', {}, 'A large step. How it can be seen'), l.how.map(h => el('p', {}, prose(sentence(h))))) : null));
  return [[],
    r.lines.length ? el('ol', { className: 'working sheet' }, r.lines.map(line)) : null,
    r.forms.length ? el('div', { className: 'notes' }, el('p', {}, 'Write lines below the statement, or take a form with its parts named and fill it in:')) : null,
    r.forms.length ? el('ul', { className: 'links' }, r.forms.map(f => el('li', {}, go(f.text, f.query)))) : null,
    r.hints.length ? el('div', { className: 'notes hints' }, r.hints.map((h, k) => el('p', {}, el('strong', {}, r.hints.length > 1 ? `Hint ${k + 1}. ` : 'Hint. '), prose(sentence(h))))) : null,
    r.hint ? el('p', { className: 'more-steps' }, go(r.hints.length ? 'Another hint' : 'Hint', r.hint)) : null];
}

// ---------- exercises ----------
/** A sheet of exercises gets a field for each answer, and so does a single one. On paper it is a sheet again, with lines to write on. */
function exercises(box) {
  // The last line of a sheet names it, whatever it was asked for with
  const [all, kind, topic, level, number, count] = / comes again with ((Exercise|ExerciseSheet)\["([^"]+)", "(\w+)", (\d+), (\d+)\])/.exec(box.textContent)?.slice(1) || [];
  if (!all || !host.value) return null;
  const done = new Set(), score = el('p', { className: 'score', role: 'status' });
  const field = (one, k, of) => {
    const input = el('input', { type: 'text', autocomplete: 'off', autocapitalize: 'none', spellcheck: false, ariaLabel: `Answer to exercise ${k + 1}` });
    const told = el('p', { className: 'told', role: 'status' });
    let hint = 0;
    const tell = (v, kind = '') => { told.className = `told ${kind}`; told.replaceChildren(prose(v)); };
    const get = async (code, put) => { const v = await host.value(code).catch(() => null); if (v == null) tell('That could not be done just now. Try it again in a moment.'); else put(v); };
    const mark = v => {
      const right = /^Right\./.test(v);
      tell(v, right ? 'good' : /^Not right/.test(v) ? 'bad' : '');
      if (right) done.add(k); else done.delete(k);
      score.textContent = done.size && of > 1 ? `${done.size} of ${of} right` : '';
    };
    const check = () => input.value.trim() && get(`CheckExercise[${one}, ${JSON.stringify(input.value)}]`, mark);
    const small = (text, onclick) => el('button', { type: 'button', onclick, ariaLabel: `${text}, exercise ${k + 1}` }, text);
    input.addEventListener('keydown', e => { if (e.key === 'Enter') { e.preventDefault(); check(); } });
    return el('div', { className: 'try' }, el('div', {}, input, small('Check', check), small('Hint', () => get(`HintFor[${one}, ${hint + 1}]`, v => { hint++; tell(v); })), host.ask('Solution', `SolutionOf[${one}]`)), told);
  };
  if (kind === 'Exercise') return el('div', { className: 'exercise' }, field(all, 0, 1), el('div', { className: 'more-steps' }, host.ask('Another one like this', `AnotherOne[${all}]`)));
  [...box.querySelectorAll('td')].filter(d => /^_{9,}$/.test(d.textContent)).forEach((cell, k) => {
    cell.parentNode.classList.add('exercise');
    cell.replaceChildren(el('span', { className: 'line' }, cell.textContent), field(`ExercisesOf[${all}][[${k + 1}]]`, k, +count));
  });
  // The key goes onto a page of its own
  [...box.querySelectorAll('.qb-bold')].find(d => d.textContent.startsWith('Answers to sheet'))?.parentNode.classList.add('key');
  const next = (l, n) => `Practice["${topic}", ${count}, "${l}", ${n}]`;
  return el('div', { className: 'more-steps' }, score, host.ask('Another sheet like this', next(level, +number + 1)), level === 'hard' ? null : host.ask('A harder one', next(level === 'easy' ? 'medium' : 'hard', number)),
    box.textContent.includes('Answers to sheet') ? null : host.ask('Answers', `AnswerKey[${all}]`));
}

// ---------- inputs ----------
// Positions are computed on whole numbers, so that 0.1 + 0.2 is 0.3 on a slider.
function grid(k) {
  const d = Math.max(...[k.from, k.to, k.step].map(t => (t.split('.')[1] || '').length));
  const big = t => { const [a, b = ''] = t.replace('-', '').split('.'); const v = BigInt((a || '0') + b.padEnd(d, '0')); return t.startsWith('-') ? -v : v; };
  const plain = [k.from, k.to, k.step].every(t => /^-?\d*\.?\d*$/.test(t));
  if (!plain) {
    const [a, b, s] = [k.from, k.to, k.step].map(Number);
    return { n: Math.floor((b - a) / s + 1e-9), at: i => String(+(a + i * s).toPrecision(12)), near: v => Math.round((v - a) / s) };
  }
  const [a, b, s] = [big(k.from), big(k.to), big(k.step)];
  const text = v => {
    const m = (v < 0n ? -v : v).toString().padStart(d + 1, '0');
    const t = d ? `${m.slice(0, -d)}.${m.slice(-d)}`.replace(/\.?0+$/, '') : m;
    return v < 0n ? `-${t}` : t;
  };
  return { n: Number((b - a) / s), at: i => text(a + BigInt(i) * s), near: v => Math.round((v - Number(k.from)) / Number(k.step)) };
}
const PLAY = '<svg viewBox="0 0 20 20" aria-hidden="true"><path d="M7 4.5v11l8.5-5.5z"/></svg>', PAUSE = '<svg viewBox="0 0 20 20" aria-hidden="true"><path d="M7 5v10M13 5v10"/></svg>';
/** One input with its label: `put(value)` for what it is moved to, `rest()` when the hand lets go. */
function knob(k, { id = `in-${++knobs}`, put, rest = () => {}, busy = () => false, change = () => {}, more = null }) {
  const said = k.label || k.name, name = el('label', { textContent: said }), go = v => { change(); put(v); };
  const shown = j => (k.names ? k.names[j] : human(k.choices[j]).replace(/^"(.*)"$/, '$1'));
  const node = (...v) => el('div', { className: `knob ${k.look || 'slider'}${said.length > 12 ? ' long' : ''}` }, name, ...v, more);
  if (k.look === 'tick') {
    const b = el('input', { type: 'checkbox', id, onchange: () => { rest(); go(k.choices[+b.checked]); rest(); } });
    name.htmlFor = id;
    return { node: node(b), set: v => { b.checked = v === k.choices[1]; } };
  }
  if (k.look === 'menu') {
    const m = el('select', { id, onchange: () => { rest(); go(k.choices[m.selectedIndex]); rest(); } }, k.choices.map((_, j) => el('option', {}, shown(j))));
    name.htmlFor = id;
    return { node: node(m), set: v => { m.selectedIndex = k.choices.indexOf(v); } };
  }
  if (k.choices) {
    const bs = k.choices.map((v, j) => el('button', { type: 'button', textContent: shown(j), onclick: () => { rest(); go(v); } }));
    const group = el('div', { className: 'choices' }, ...bs);
    group.setAttribute('role', 'group');
    group.setAttribute('aria-label', said);
    return { node: node(group), set: v => bs.forEach((b, j) => b.setAttribute('aria-pressed', String(k.choices[j] === v))) };
  }
  if (k.from == null) {
    const f = el('input', { className: 'field', id, value: k.value, autocomplete: 'off', spellcheck: false, onchange: () => { rest(); go(f.value); rest(); }, onkeydown: e => { if (e.key === 'Enter') { e.preventDefault(); f.blur(); } } });
    name.htmlFor = id;
    return { node: node(f), set: v => { if (document.activeElement !== f) f.value = v; } };
  }
  const g = grid(k);
  const r = el('input', { type: 'range', min: 0, max: g.n, step: 1, id });
  name.htmlFor = id;
  const num = el('input', { className: 'num', inputMode: 'decimal', ariaLabel: `Value of ${said}` });
  num.setAttribute('aria-label', `Value of ${said}`);
  let held = false, timer = null, up = 1;
  const show = v => { if (!held) { r.value = g.near(Number(v)); r.setAttribute('aria-valuetext', v); } if (document.activeElement !== num) num.value = v; };
  r.addEventListener('pointerdown', () => { held = true; });
  for (const e of ['pointerup', 'pointercancel', 'blur']) r.addEventListener(e, () => { held = false; rest(); });
  r.addEventListener('input', () => { const v = g.at(+r.value); num.value = v; r.setAttribute('aria-valuetext', v); go(v); });
  num.addEventListener('change', () => { rest(); go(num.value.trim()); });
  num.addEventListener('keydown', e => { if (e.key === 'Enter') num.blur(); });
  const b = el('button', { className: 'icon', type: 'button', title: 'Play', innerHTML: PLAY });
  b.setAttribute('aria-label', `Play ${said}`);
  b.onclick = () => {
    if (timer) { clearInterval(timer); timer = null; b.innerHTML = PLAY; b.setAttribute('aria-label', `Play ${said}`); rest(); return; }
    b.innerHTML = PAUSE;
    b.setAttribute('aria-label', `Pause ${said}`);
    if (+r.value >= g.n) up = -1;
    timer = setInterval(() => {
      if (!b.isConnected) { clearInterval(timer); return; }
      if (busy()) return; // the results set the pace
      let i = +r.value + up * Math.max(1, Math.round(g.n / 100));
      if (i >= g.n) { i = g.n; up = -1; } else if (i <= 0) { i = 0; up = 1; }
      r.value = i;
      const v = g.at(i);
      num.value = v;
      go(v);
    }, Math.min(600, Math.max(60, 6000 / g.n))); // a few steps are shown one after the other, many as a film
  };
  return { node: node(r, num, b), set: show };
}
/** Bring `a` into the form of `b`, and leave what somebody has in the hand: inputs, buttons and opened parts. */
function morph(a, b) {
  if (a.nodeName !== b.nodeName || a.dataset?.input !== b.dataset?.input) return a.replaceWith(b);
  if (a.dataset?.input != null || a.isEqualNode(b)) return;
  if (a.nodeType !== 1 || !a.querySelector('[data-input],[data-press],details')) return a.replaceWith(b);
  if (a.nodeName !== 'DETAILS') for (const { name, value } of b.attributes) a.setAttribute(name, value);
  const old = [...a.childNodes], fresh = [...b.childNodes];
  fresh.forEach((n, k) => (old[k] ? morph(old[k], n) : a.append(n)));
  old.slice(fresh.length).forEach(n => n.remove());
}
/** The message for the engine: the number of a button or nothing, the letters with their values, and what they stand in. */
const turned = m => `${m.press ?? ''}\n${m.set.map(([n, v]) => `${n}\t${v}`).join('\n')}\n\n${m.source}`;
/** A result with inputs in it. Each move is worked out by the engine; while it works, the last wish waits. */
function moving(c) {
  const box = el('div', { className: 'layout', innerHTML: c.html }), told = el('p', { className: 'dim' }), dials = [], source = c.live.source;
  let values = new Map(), wish = false, presses = [], working = false;
  const fill = card => {
    if (card !== c) { const n = el('div', { innerHTML: card.html }); box.childNodes.length === n.childNodes.length ? [...box.childNodes].forEach((x, k) => morph(x, n.childNodes[k])) : box.replaceChildren(...n.childNodes); }
    const seen = {}, all = card.live.inputs.filter(k => k.look !== 'hidden');
    box.querySelectorAll('[data-input]').forEach(at => {
      const name = at.dataset.input, k = all.filter(k => k.name === name)[seen[name] = (seen[name] ?? -1) + 1];
      if (!k || at.firstElementChild) return;
      const d = knob(k, { put: v => { values.set(name, v); wish = true; work(); }, busy: () => working });
      dials.push([name, d]);
      at.replaceChildren(d.node);
    });
    if (!wish) values = new Map(card.live.inputs.map(k => [k.name, k.value]));
    for (const [n, d] of dials) d.set(values.get(n));
    told.replaceChildren(prose(card.live.said.map(sentence).join(' ')));
  };
  const work = async () => {
    if (working) return;
    working = true;
    while (wish || presses.length) {
      const press = wish ? null : presses.shift(), set = [...values];
      wish = false;
      const r = await host.turn({ source, set, press });
      if (r?.card) fill(r.card);
      else if (r?.error) { told.textContent = sentence(r.error); values = new Map(set); }
      else if (box.isConnected) {
        // The engine has something else to do
        await new Promise(f => setTimeout(f, 300));
        if (press == null) wish = true; else presses.unshift(press);
      }
    }
    working = false;
  };
  box.addEventListener('click', e => { const b = e.target.closest('[data-press]'); if (b) { presses.push(+b.dataset.press); work(); } });
  fill(c);
  return [wide(box, c.title), told];
}

// ---------- a sheet ----------
/** A sheet whose cells are typed into. The engine works out every change and gives a new sheet; the old ones are kept for undo. */
function cells(c) {
  const box = el('div', { className: 'layout cells' }), told = el('p', { className: 'dim', role: 'status' }), kept = el('span'), MOST = [60, 20];
  const past = [c], name = (r, k) => String.fromCharCode(65 + k) + (r + 1);
  let now = 0, r = 0, k = 0, high = 1, across = 1, field = null, wishes = [], working = false;
  const typed = (r, k) => past[now].live.cells[r]?.[k] ?? '', td = () => box.querySelector('tbody').rows[r + 1].cells[k + 1];
  const undo = el('button', { type: 'button', textContent: 'Undo', onclick: () => go(-1) }), redo = el('button', { type: 'button', textContent: 'Redo', onclick: () => go(1) });
  const fill = () => {
    // The engine may answer while the next cell is being typed: the text and the caret stay
    const had = box.contains(document.activeElement), open = field && [field.value, field.selectionStart];
    field = null;
    box.innerHTML = past[now].html;
    const t = box.querySelector('table'), all = [...t.rows];
    // One empty row and one empty column more, to go on in
    if (all[0].cells.length <= MOST[1]) all.forEach((w, j) => w.append(j ? el('td') : el('th', { scope: 'col', textContent: String.fromCharCode(64 + all[0].cells.length) })));
    if (all.length <= MOST[0]) t.tBodies[0].append(el('tr', {}, el('th', { scope: 'row', className: 'qb-right', textContent: all.length }), [...all[0].cells].slice(1).map(() => el('td'))));
    high = t.rows.length - 1;
    across = t.rows[0].cells.length - 1;
    t.setAttribute('role', 'grid');
    t.setAttribute('aria-label', 'A sheet. Type into its cells');
    for (const [i, w] of [...t.rows].slice(1).entries()) for (const [j, d] of [...w.cells].slice(1).entries()) {
      const f = typed(i, j), hint = d.querySelector('.qb-hint');
      d.tabIndex = -1;
      d.setAttribute('role', 'gridcell');
      d.setAttribute('aria-label', `${name(i, j)}: ${d.textContent || 'empty'}${f.startsWith('=') ? `, ${f}` : ''}`);
      if (hint) { hint.removeAttribute('tabindex'); d.title = f; }
    }
    [r, k] = [Math.min(r, high - 1), Math.min(k, across - 1)];
    td().tabIndex = 0;
    if (open) { edit(open[0]); field.setSelectionRange(open[1], open[1]); } else if (had) td().focus({ preventScroll: true });
    undo.disabled = !now;
    redo.disabled = now === past.length - 1;
    const code = past[now].live.source;
    kept.replaceChildren(...now ? [host.more({ call: code, query: code })].filter(Boolean) : []);
  };
  const tell = v => told.replaceChildren(prose(v.map(sentence).join(' ')));
  const go = d => {
    if (working || !past[now + d]) return;
    close(false);
    now += d;
    fill();
    tell(past[now].live.said);
  };
  const move = (i, j) => { td().tabIndex = -1; [r, k] = [Math.max(0, Math.min(high - 1, i)), Math.max(0, Math.min(across - 1, j))]; td().tabIndex = 0; td().focus(); };
  const edit = text => {
    const d = td();
    field = el('input', { className: 'field', value: text, autocomplete: 'off', autocapitalize: 'none', spellcheck: false, enterKeyHint: 'next', ariaLabel: `Cell ${name(r, k)}` });
    field.setAttribute('aria-label', `Cell ${name(r, k)}`);
    field.addEventListener('blur', e => { if (e.target === field) close(true); });
    d.replaceChildren(field);
    field.focus();
  };
  const close = save => {
    if (!field) return;
    const v = field.value, f = field;
    field = null;
    if (save && v !== typed(r, k)) { f.replaceWith(v); put([[name(r, k), v]]); return; }
    // The cell as it was
    const was = el('div', { innerHTML: past[now].html }).querySelector('tbody').rows[r + 1]?.cells[k + 1];
    f.replaceWith(...was ? was.childNodes : []);
  };
  const put = async v => {
    wishes.push(...v);
    if (working) return;
    working = true;
    while (wishes.length) {
      const set = wishes, a = (wishes = [], await host.turn({ source: past[now].live.source, set, press: null }));
      if (a?.card) { past.splice(++now, Infinity, a.card); fill(); tell(a.card.live.said); }
      else if (a?.error) { fill(); tell([a.error]); }
      else if (box.isConnected) { wishes.unshift(...set); await new Promise(f => setTimeout(f, 300)); }
    }
    working = false;
  };
  box.addEventListener('click', e => {
    const d = e.target.closest('td');
    if (!d || d.contains(field)) return;
    close(true);
    move(d.parentNode.rowIndex - 1, d.cellIndex - 1);
    edit(typed(r, k));
  });
  box.addEventListener('keydown', e => {
    const step = { Enter: [e.shiftKey ? -1 : 1, 0], Tab: [0, e.shiftKey ? -1 : 1], ArrowUp: [-1, 0], ArrowDown: [1, 0], ArrowLeft: [0, -1], ArrowRight: [0, 1], Home: [0, -k] }[e.key];
    const ctrl = e.ctrlKey || e.metaKey, z = ctrl && !e.altKey && /^[zy]$/i.test(e.key);
    if (e.isComposing) return;
    if (field) {
      // Undo inside of a field is the browser's
      e.stopPropagation();
      if (e.key === 'Escape') { e.preventDefault(); close(false); td().focus(); }
      else if (e.key === 'Enter' || e.key === 'Tab') { e.preventDefault(); close(true); move(r + step[0], k + step[1]); }
      return;
    }
    if (z) go(e.shiftKey || /y/i.test(e.key) ? 1 : -1);
    else if (ctrl || e.altKey || e.key === 'Tab') return; // Tab leaves the sheet
    else if (e.key === 'Enter' || e.key === 'F2') edit(typed(r, k));
    else if (step) move(r + step[0], k + step[1]);
    else if (e.key === 'Delete' || e.key === 'Backspace') { if (typed(r, k)) put([[name(r, k), '']]); }
    else if ([...e.key].length === 1) edit(e.key);
    else return;
    e.preventDefault();
    e.stopPropagation();
  });
  // Cells that were copied elsewhere come with tabs and lines between them
  box.addEventListener('paste', e => {
    const t = e.clipboardData.getData('text/plain').replace(/\r?\n$/, '');
    e.stopPropagation();
    if (field && !/[\t\n]/.test(t)) return;
    e.preventDefault();
    close(false);
    put(t.split(/\r?\n/).slice(0, MOST[0] - r).flatMap((l, i) => l.split('\t').slice(0, MOST[1] - k).map((v, j) => [name(r + i, k + j), v])));
  });
  fill();
  told.textContent = 'Choose a cell and type. A formula begins with =. Enter goes down, Tab to the right.';
  return [wide(box, c.title), el('p', { className: 'sheet-bar' }, undo, redo, kept), told];
}

// ---------- pictures ----------
const save = (blob, name) => { const a = el('a', { href: URL.createObjectURL(blob), download: name }); a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 5000); };
const pictures = new WeakMap(); // the open view of each picture, for saving what is seen
const sources = new WeakMap(); // and its source, with the inputs where they were moved to
function svgButton(c) {
  if (!c.scene.source) return null;
  const b = el('button', { type: 'button', textContent: 'SVG', title: 'Save as an SVG drawing' });
  b.setAttribute('aria-label', 'Save this picture as an SVG drawing');
  b.onclick = async () => {
    const v = c.scene.dim === 2 && pictures.get(c)?.view;
    try { save(new Blob([(await host.draw({ source: sources.get(c) || c.scene.source, box: v ? [...v.x, ...v.y, 720, 460] : [720, 460], svg: true })).svg], { type: 'image/svg+xml' }), 'quod-plot.svg'); }
    catch (e) { host.say(`The drawing could not be saved: ${e.message}`); }
  };
  return b;
}
// The pieces are copies: the plot notes things in them, and an answer that changes is drawn again under the reader's hand
/** The engine cuts a long name anywhere. What it left open is closed again, so that the name is still read as a formula. */
const short = n => {
  const cut = n.replace(/[\s+*/(-]*\w*(\.\.\.|…)$/, ' …');
  const open = cut === n ? [] : [...cut].reduce((s, c) => (c === '[' || c === '(' ? [c === '[' ? ']' : ')', ...s] : c === s[0] ? s.slice(1) : s), []);
  return human(cut + open.join(''));
};
const readable = s => ({ ...s, items: s.items?.map(i => ({ ...i })), legend: s.legend.map(([c, n]) => [c, short(n)]), ...s.features && { features: s.features.map(f => ({ ...f, text: human(f.text) })) } });
/** The source of a Manipulate whose inputs begin where they were moved to. The inputs stand behind the picture, so each is looked for from the end. */
function moved(scene, values) {
  return scene.controls.reduce((t, k) => {
    const v = k.options ? k.options[values[k.name]] : String(values[k.name]).replace('e', '*^'), at = [`{{${k.name}, `, `{${k.name}, `].map(s => t.lastIndexOf(s)), first = at[0] >= 0;
    const from = first ? at[0] : at[1];
    if (from < 0) return t;
    if (!first) return `${t.slice(0, from)}{{${k.name}, ${v}}, ${t.slice(from + k.name.length + 3)}`;
    const old = from + k.name.length + 4, end = old + t.slice(old).search(/[,}]/);
    return t.slice(0, old) + v + t.slice(end);
  }, scene.source);
}
function picture(box, c) {
  // What draws comes last, so that nobody waits for it
  if (!window.QuodPlot?.mount || !window.QuodPlot3D) { addEventListener('DOMContentLoaded', () => { if (box.isConnected) picture(box, c); }, { once: true }); return; }
  const scene = c.kind === 'bars' ? columns(c) : c.scene;
  if (c.kind !== 'plot' || !scene.source) { pictures.set(c, QuodPlot.mount(box, readable(scene))); return; }
  sources.set(c, scene.source);
  const at = async (x, y, w, h) => readable((await host.draw({ source: sources.get(c), box: [...x, ...y, w, h] })).scene);
  pictures.set(c, QuodPlot.mount(box, readable(scene), {
    resample: b => at(b.x, b.y, b.width, b.height),
    control: (v, b) => { sources.set(c, moved(scene, v)); const d = box.querySelector('canvas'); return at(b ? b.x : [], b ? b.y : [], d.clientWidth, d.clientHeight); },
  }));
}
const PNG = 'data:image/png;base64,';
/** A picture made of points can be saved as it is shown, which for a very large one is with fewer points. */
function pngButton(box) {
  const b = el('button', { type: 'button', textContent: 'Save PNG', title: 'Save this picture as it is shown here' });
  b.onclick = () => save(new Blob([Uint8Array.from(atob(box.querySelector('image').getAttribute('href').slice(PNG.length)), c => c.charCodeAt(0))], { type: 'image/png' }), 'quod-picture.png');
  return b;
}
/** The bytes of a file as the engine can read them. It reads PNG and BMP itself; every other picture is unpacked by the
    browser here on this device and lent as a PNG, with `.png` behind its name. */
async function lent(f) {
  // A name is one word of the question that follows
  const name = f.name.replace(/[\/\\\s"]+/g, '_') || 'file';
  if (!(f.type.startsWith('image/') && f.type !== 'image/svg+xml' || /\.(jpe?g|webp|gif|avif|heic|heif|tiff?)$/i.test(name)) || /\.(png|bmp)$/i.test(name)) return { name, bytes: new Uint8Array(await f.arrayBuffer()) };
  const p = await createImageBitmap(f).catch(() => { throw Error(`This browser cannot show ${f.name}. Save the picture as PNG or JPEG and choose it again.`); });
  const share = Math.min(1, Math.sqrt(12e6 / (p.width * p.height))), n = el('canvas', { width: Math.floor(p.width * share), height: Math.floor(p.height * share) });
  const pen = n.getContext('2d', { alpha: !/\.jpe?g$/i.test(name) && f.type !== 'image/jpeg' });
  pen.imageSmoothingQuality = 'high';
  pen.drawImage(p, 0, 0, n.width, n.height);
  const said = share < 1 ? `${f.name} has ${p.width} by ${p.height} points. Here it is used with ${n.width} by ${n.height}.` : '';
  p.close();
  const b = await new Promise(done => n.toBlob(done, 'image/png'));
  if (!b) throw Error(`This browser cannot turn ${f.name} into a PNG.`);
  return { name: `${name}.png`, bytes: new Uint8Array(await b.arrayBuffer()), said };
}
/** A drawing from an area. What can be pulled is worked out again by the engine for every place, so the picture never shows
    something that was not computed. The markup is our own, like the formulas. */
function drawing(c) {
  const box = el('div', { className: 'drawing' }), told = el('p', { className: 'dim how' }), at = {}, shown = {};
  told.setAttribute('role', 'status');
  let held = null, last = null, asked = null, waiting = false, goal = null; // the handle in the hand, where it was moved to, what is wanted next, a question under way, the last place asked for
  const fill = card => {
    c = card;
    box.innerHTML = c.svg;
    box.querySelectorAll('[data-handle]').forEach(h => {
      const k = +h.dataset.handle, c = h.querySelector('circle');
      at[k] = [+c.getAttribute('cx'), +c.getAttribute('cy')];
      for (const [n, v] of [['tabindex', '0'], ['role', 'button'], ['aria-label', `${h.querySelector('title').textContent}. Move it with the arrow keys`]]) h.setAttribute(n, v);
      if (k === held) h.classList.add('held');
    });
    for (const s of c.sliders) shown[s.handle]?.(s.value);
    box.trim();
  };
  // The engine leaves room above and below for what may be pulled there. Until it is, that room is not shown
  let edge = null;
  box.trim = () => {
    const s = box.firstElementChild, v = s?.viewBox?.baseVal;
    if (!box.isConnected || !v?.height || s.trimmed) return;
    const b = s.getBBox(), [low, high] = [v.y, v.y + v.height];
    edge = [Math.max(low, Math.min(b.y - 10, edge?.[0] ?? high)), Math.min(high, Math.max(b.y + b.height + 10, edge?.[1] ?? low))];
    s.trimmed = true;
    if (!b.height || v.height - edge[1] + edge[0] < 24) { edge = [low, high]; return; }
    s.setAttribute('viewBox', `${v.x} ${edge[0]} ${v.width} ${edge[1] - edge[0]}`);
    s.removeAttribute('width');
    s.removeAttribute('height');
  };
  // While something is moving a draft will do. The full picture has to follow, however busy the engine is.
  const pull = async (k, to, draft) => {
    asked = [k, to, draft];
    goal = [k, to];
    if (waiting) return;
    waiting = true;
    while (asked) {
      const [handle, place, rough] = asked, keys = document.activeElement?.dataset?.handle;
      asked = null;
      const r = await host.pull({ source: c.source, handle, at: place, draft: rough });
      if (r?.card) {
        fill(r.card);
        if (keys != null) box.querySelector(`[data-handle="${keys}"]`)?.focus({ preventScroll: true });
        if (r.draft) told.replaceChildren('Draft: ', prose(r.reading)); else told.replaceChildren('Now: ', prose(r.reading), '. ', host.more(r));
      } else if (r?.error) told.textContent = sentence(r.error);
      else if (!rough && box.isConnected) {
        await new Promise(f => setTimeout(f, 300));
        asked ||= [handle, place, rough];
      }
    }
    waiting = false;
  };
  const place = e => { const s = box.firstElementChild, p = new DOMPoint(e.clientX, e.clientY).matrixTransform(s.getScreenCTM().inverse()); return [p.x, p.y]; };
  box.addEventListener('pointerdown', e => {
    if (!e.target.closest('[data-handle]')) return;
    // Of two points that lie close together the nearer one is meant
    const p = place(e), far = h => Math.hypot(...at[+h.dataset.handle].map((x, j) => x - p[j]));
    const h = [...box.querySelectorAll('[data-handle]')].reduce((a, b) => far(b) < far(a) ? b : a);
    e.preventDefault();
    h.focus({ preventScroll: true });
    held = +h.dataset.handle;
    // The box stays while the drawing in it is replaced
    box.setPointerCapture(e.pointerId);
  });
  // A finger on a point pulls it, and anywhere else it scrolls the page. Chromium does not heed touch-action inside of an SVG
  box.addEventListener('touchstart', e => { if (e.target.closest('[data-handle]')) e.preventDefault(); }, { passive: false });
  box.addEventListener('pointermove', e => { if (held != null) pull(held, last = place(e), true); });
  for (const n of ['pointerup', 'pointercancel']) box.addEventListener(n, () => {
    const k = held;
    held = null;
    if (k != null && last) pull(k, last, false);
    last = null;
  });
  box.addEventListener('keydown', e => {
    const h = e.target.closest('[data-handle]'), d = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key];
    if (!h || !d) return;
    e.preventDefault();
    e.stopPropagation();
    // On a grid the next place of it, otherwise a little. On a line or a circle right and up go on, left and down go back
    const k = +h.dataset.handle, side = h.dataset[d[0] - d[1] > 0 ? 'next' : 'prev'];
    if (side) return void pull(k, side.split(' ').map(Number), false);
    const far = (+h.dataset.step || 8) * (e.shiftKey ? 4 : 1);
    // Keys may come faster than the answers: each goes on from the last place asked for, whether a key or the mouse led there
    const from = waiting && goal[0] === k ? goal[1] : at[k];
    pull(k, from.map((x, j) => x + d[j] * far), false);
  });
  const sliders = c.sliders.map(s => {
    const own = el('input', { type: 'range', min: s.from, max: s.to, step: s.step || (s.to - s.from) / 100, value: s.value }), says = el('output');
    shown[s.handle] = v => { says.textContent = String(v).replace('-', '−'); own.setAttribute('aria-valuetext', v); if (document.activeElement !== own) own.value = v; };
    own.oninput = () => pull(s.handle, [+own.value, 0], true);
    own.onchange = () => pull(s.handle, [+own.value, 0], false);
    return el('label', {}, el('span', {}, prose(s.name)), own, says);
  });
  fill(c);
  const points = c.handles - c.sliders.length;
  told.textContent = [points ? `Drag the round point${points > 1 ? 's' : ''}.` : '', sliders.length ? `Move the slider${sliders.length > 1 ? 's' : ''} to see what the letter${sliders.length > 1 ? 's do' : ' does'}.` : ''].filter(Boolean).join(' ');
  return [box, c.sound ? player(c) : null, box.querySelector('image') ? el('div', { className: 'sliders' }, pngButton(box)) : null, sliders.length ? el('div', { className: 'sliders' }, sliders) : null, c.handles ? told : null];
}
// One sound at a time, and none before somebody asks for it. The loudness stays for the next one.
let speaker = null, playing = null, loudness = 0.3;
/** The button under a picture of a sound: play and stop, how loud, and the file. It begins and ends softly, for the ears and
    against the click of a wave that is cut. */
function player(c) {
  const bytes = () => Uint8Array.from(atob(c.sound), x => x.charCodeAt(0));
  const b = el('button', { className: 'icon', type: 'button' }), loud = el('input', { type: 'range', min: 0, max: 1, step: 0.01, value: loudness, ariaLabel: 'How loud' }), told = el('span', { className: 'dim' });
  told.setAttribute('role', 'status');
  const show = on => { b.innerHTML = on ? PAUSE : PLAY; b.title = on ? 'Stop' : 'Play'; b.setAttribute('aria-label', on ? 'Stop the sound' : 'Play the sound'); };
  let own = null, buffer = null;
  const stop = () => {
    if (!own) return;
    const { source, gain } = own, t = speaker.currentTime;
    own = playing = null;
    gain.gain.cancelScheduledValues(t);
    gain.gain.setTargetAtTime(0, t, 0.01);
    source.onended = null;
    source.stop(t + 0.06);
    show(false);
  };
  b.onclick = async () => {
    if (own) return stop();
    playing?.();
    try {
      speaker ||= new AudioContext();
      await speaker.resume();
      buffer ||= await speaker.decodeAudioData(bytes().buffer);
    } catch { told.textContent = 'This browser cannot play the sound. The file can be saved.'; return; }
    playing?.();
    const source = speaker.createBufferSource(), gain = speaker.createGain();
    source.buffer = buffer;
    gain.gain.setValueAtTime(0, speaker.currentTime);
    gain.gain.linearRampToValueAtTime(loud.value ** 2, speaker.currentTime + 0.05);
    source.connect(gain).connect(speaker.destination);
    source.onended = () => { own = playing = null; show(false); };
    source.start();
    own = { source, gain };
    playing = stop;
    show(true);
  };
  loud.oninput = () => { loudness = +loud.value; own?.gain.gain.setTargetAtTime(loudness ** 2, speaker.currentTime, 0.02); };
  show(false);
  return el('div', { className: 'sliders' }, el('label', {}, b, loud, told), el('button', { type: 'button', textContent: 'Save WAV', onclick: () => save(new Blob([bytes()], { type: 'audio/wav' }), 'quod-sound.wav') }));
}
/** A list of labelled heights as a scene for plot.js. Its grade is that of the page, so the picture states none. */
function columns(c) {
  const top = Math.max(...c.bars.map(b => Math.abs(b.height))), [size, unit] = [[1e12, 'trillion'], [1e9, 'billion'], [1e6, 'million']].find(u => top >= u[0]) || [1, ''];
  const v = c.bars.map(b => b.height / size), hi = Math.max(...v, 0), lo = Math.min(...v, 0), n = v.length, every = Math.ceil(n / 7), pad = (hi - lo) * 0.06 || 1;
  return {
    dim: 2, title: '', source: '', grade: 'none', reason: '', notes: [], controls: [], legend: [], features: [], live: false, equal: false, axes: true,
    x: { lo: -0.6, hi: n - 0.4, log: false, pi: false, label: '', names: c.bars.flatMap((b, k) => k % every ? [] : [[k, b.label]]) },
    y: { lo: lo < 0 ? lo - pad : 0, hi: hi + pad, log: false, pi: false, label: unit, names: [] },
    items: [{ k: 'bars', h: false, b: c.bars.map((b, k) => [k - 0.4, k + 0.4, 0, v[k], b.marked ? 1 : 0, `${b.label}: ${b.height.toLocaleString('en', { maximumSignificantDigits: 6 })}`]) }],
  };
}
function numberLine(spans) {
  const NS = 'http://www.w3.org/2000/svg', W = host.width() < 500 ? 360 : 640, L = 40, y = 26;
  const svg = (tag, at, text) => { const n = document.createElementNS(NS, tag); for (const k in at) n.setAttribute(k, at[k]); if (text) n.append(text); return n; };
  const ends = spans.flatMap(s => [s.from, s.to]).filter(v => v != null), a = Math.min(...ends, ends.length ? Infinity : 0), b = Math.max(...ends, ends.length ? -Infinity : 0), room = (b - a) * 0.25 || 1;
  const X = v => L + (v - (a - room)) / (b - a + 2 * room) * (W - 2 * L);
  const words = spans.map(s => s.from != null && s.from === s.to ? s.fromText : `${s.from == null ? 'everything' : `${s.fromText}${s.fromClosed ? '' : ' (not included)'}`} up to ${s.to == null ? 'infinity' : `${s.toText}${s.toClosed ? '' : ' (not included)'}`}`).join(', and ');
  const n = svg('svg', { class: 'line', viewBox: `0 0 ${W} 62`, role: 'img', 'aria-label': `Number line: ${words}` });
  n.append(svg('path', { d: `M4 ${y}H${W - 4}M12 ${y - 5}L4 ${y}L12 ${y + 5}M${W - 12} ${y - 5}L${W - 4} ${y}L${W - 12} ${y + 5}` }));
  for (const s of spans) n.append(svg('path', { class: 'set', d: `M${s.from == null ? 5 : X(s.from)} ${y}H${s.to == null ? W - 5 : X(s.to)}` }));
  const told = new Set();
  for (const s of spans) for (const [v, t, c] of [[s.from, s.fromText, s.fromClosed], [s.to, s.toText, s.toClosed]]) {
    if (v == null) continue;
    n.append(svg('circle', { cx: X(v), cy: y, r: 5, class: c ? '' : 'open' }));
    if (!told.has(v)) { told.add(v); n.append(svg('text', { x: X(v), y: y + 26 }, prose(t).textContent)); }
  }
  return n;
}
return { el, math, human, prose, piece, inline, sentence, because, GRADES, mark, copy, wide, reach, broken, whole, CARDS, picture, knob, turned, lent };
};
