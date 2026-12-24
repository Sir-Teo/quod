// The Ask page. One question at a time: the address holds it, a worker computes it, the page shows it.
// The form of what the worker sends is described in docs/ASK.md.
'use strict';
const $ = s => document.querySelector(s);
const el = (tag, props = {}, ...kids) => {
  const n = Object.assign(document.createElement(tag), props);
  n.append(...kids.flat().filter(k => k != null && k !== ''));
  return n;
};
const keep = {
  get(k) { try { return localStorage.getItem(k); } catch { return null; } },
  set(k, v) { try { localStorage.setItem(k, v); } catch { /* storage is off */ } },
};
const link = q => `#q=${encodeURIComponent(q)}`;
const ask = (text, q, props) => el('a', { href: link(q), ...props }, text);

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
/** Text from the engine writes formulas as the language does: Sqrt[x], 2*Pi. People write √x, 2π. */
function human(text) {
  let t = String(text).replace(/\bPi\b/g, 'π').replace(/\b(Infinity|infinity)\b/g, '∞').replace(/\bE\^/g, 'e^'), before;
  do { before = t; t = t.replace(/\b([A-Za-z]\w*)\[([^[\]]*)\]/g, call); } while (t !== before);
  t = t.replace(/(\d)\*(?=[a-zA-Zπ√(])/g, '$1').replace(/ \* /g, ' × ').replace(/\*/g, '·')
    .replace(/<=/g, '≤').replace(/>=/g, '≥').replace(/!=/g, '≠').replace(/->/g, '→').replace(/==/g, '=')
    .replace(/ - /g, ' − ').replace(/(^|[\s(,=^[{/|])-(?=[\d.√π∞(]|[a-z]\b)/g, '$1−');
  return t;
}
/** The same with powers and indices set as such. */
function prose(text, area) {
  const t = human(text);
  const out = document.createDocumentFragment(), chem = area === 'chemistry';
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
const piece = (p, area) => p.mathml && !/^-?\d[\d.]{20,}$/.test(p.text) ? math(p) : el('span', {}, prose(p.text, area));
const inline = (p, area) => { const n = piece(p, area); n.querySelector('math')?.removeAttribute('display'); return n; };
/** Reasons come as phrases; on the page they are sentences. A single letter in front is a variable and stays small. */
const sentence = t => t ? (/^[a-z]{2}/.test(t) ? t[0].toUpperCase() + t.slice(1) : t) + (/[.!?…]$/.test(t) ? '' : '.') : '';

const GRADES = {
  proved: 'Proved', exact: 'Exact', certified: 'Certified', checked: 'Checked', sourced: 'Sourced', derived: 'Derived from sources',
  estimate: 'Estimate', unverified: 'Not verified',
};
const mark = g => GRADES[g] ? el('i', { className: `mark ${g}`, title: GRADES[g] }, el('span', { className: 'sr' }, GRADES[g])) : null;

// ---------- the engine ----------
const engine = {
  module: null, rest: null, coming: null, worker: null, seq: 0, open: new Map(),
  async load(tell) {
    const r = await fetch('core.wasm');
    if (!r.ok) throw new Error(r.status === 404 ? 'The engine is missing. Run scripts/build-web.sh.' : `The server answered ${r.status}.`);
    const all = r.headers.get('content-encoding') ? 0 : +r.headers.get('content-length');
    let got = 0;
    const count = new TransformStream({ transform(c, out) { got += c.length; tell(got, all); out.enqueue(c); } });
    this.module = await WebAssembly.compileStreaming(new Response(r.body.pipeThrough(count), { headers: { 'Content-Type': 'application/wasm' } }));
    this.start();
  },
  /** The other half of the engine, fetched once. If that fails, the next question that needs it tries again. */
  more() {
    return this.coming ??= WebAssembly.compileStreaming(fetch('rest.wasm')).then(m => {
      this.rest = m;
      this.worker.postMessage({ rest: m });
    }, e => { this.coming = null; throw e; });
  },
  /** A question needs the other half, and it is not there yet: as soon as it is, everything open is asked again. */
  async wait() {
    this.worker.terminate();
    this.start();
    const w = this.worker, open = [...this.open];
    const tell = waiting => open.forEach(([, o]) => o.msg.kind === 'ask' && o.hear({ waiting }));
    tell(true);
    try { await this.more(); } catch {
      if (this.worker === w) this.stop({ crash: 'This question needs a part of the engine that could not be loaded. Ask again when there is a connection.', missing: true });
      return;
    }
    if (this.worker !== w) return;
    tell(false);
    for (const [id, o] of open) w.postMessage({ id, ...o.msg });
  },
  start() {
    const w = this.worker = new Worker('worker.js');
    this.worker.onmessage = ({ data }) => {
      if (data.wait) { if (this.worker === w) this.wait(); return; }
      this.open.get(data.id)?.hear(data);
      // An engine that broke off in the middle of something is not asked again
      if (data.crash && this.worker === w) this.stop({});
    };
    this.worker.onerror = e => { e.preventDefault(); this.stop({ crash: e.message || 'the worker did not start' }); };
    this.worker.postMessage({ wasm: this.module, rest: this.rest });
  },
  /** Send a request; `hear` gets every reply until it returns true. */
  send(msg, hear) {
    const id = ++this.seq;
    this.open.set(id, { msg, hear: data => { if (hear(data)) this.open.delete(id); } });
    this.worker.postMessage({ id, ...msg });
  },
  /** End what is running. The compiled engine is at hand, so a new worker is ready in a moment. */
  stop(why) {
    const open = [...this.open.values()];
    this.open.clear();
    this.worker.terminate();
    this.start();
    for (const o of open) o.hear(why);
  },
};
const day = () => { const d = new Date(), two = n => String(n).padStart(2, '0'); return `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())}`; };
const who = () => ({ today: day(), locale: navigator.language || '' });

// ---------- the box ----------
const q = $('#q'), go = $('#go'), page = $('#page'), start = $('#start'), reading = $('#reading'), note = $('#note');
const grow = () => { q.style.height = 'auto'; q.style.height = `${q.scrollHeight + 2}px`; };
let typing = 0, peeking = false;
q.addEventListener('input', () => { grow(); button(); clearTimeout(typing); typing = setTimeout(peek, 70); });
/** Show how the text is read so far. Only one look at a time, and none while something is being computed. */
function peek() {
  const text = q.value;
  if (now && text.trim() === now.text) { showReading(now.page); return; }
  if (!text.trim()) { reading.replaceChildren(); return; }
  if (peeking || !engine.module || busy()) return;
  peeking = true;
  engine.send({ kind: 'reading', text, ...who() }, r => {
    peeking = false;
    if (busy()) return true;
    if (q.value !== text) { peek(); return true; }
    if (r.reading) reading.replaceChildren(readAs(r.reading));
    else if (r.formula) reading.replaceChildren(el('p', {}, 'Read as ', el('span', { className: 'said' }, r.formula.verb, ' ', math(r.formula), ' ', r.formula.tail)));
    else reading.replaceChildren();
    reading.querySelectorAll('math').forEach(m => m.removeAttribute('display'));
    return true;
  });
}
q.addEventListener('keydown', e => {
  if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) { e.preventDefault(); $('#ask').requestSubmit(); }
});
$('#ask').addEventListener('submit', e => {
  e.preventDefault();
  const text = q.value.trim();
  if (stoppable() && text === now.text) { stop('Stopped.'); return; }
  if (!text) return;
  if (matchMedia('(hover: none)').matches) q.blur(); // the keyboard would cover the answer
  onward = true;
  if (location.hash === link(text)) route(); else location.hash = link(text);
});
addEventListener('keydown', e => {
  if (e.key === '/' && !e.ctrlKey && !e.metaKey && !e.altKey && !e.target.closest('input, textarea, select')) { e.preventDefault(); q.focus(); q.select(); }
  if (e.key === 'Escape' && busy()) stop('Stopped.');
});

// ---------- one question ----------
// A question holds its text, its page, the cards so far, and whether anything is still to come.
let now = null, onward = false, clock = 0;
const seen = new Map(); // finished pages, so that going back is instant
const FIRST = 40, NEXT = 20; // seconds without news after which a computation is stopped
const busy = () => !!now && !now.done;
const stoppable = () => busy() && now.sent;
const button = () => { const s = stoppable() && performance.now() - now.sent > 300 && q.value.trim() === now.text; go.textContent = s ? 'Stop' : 'Compute'; };

function route() {
  let text = '';
  try { text = decodeURIComponent(location.hash.replace(/^#(q=)?/, '')).trim(); } catch { /* a damaged address asks nothing */ }
  if (now) now.scroll = scrollY;
  const fresh = onward;
  onward = false;
  if (busy()) { const old = now; now = null; if (old.sent) engine.stop({}); }
  clearInterval(clock);
  q.value = text;
  grow();
  const on = !!text;
  start.hidden = on;
  page.hidden = !on;
  $('#asked').hidden = !on;
  $('#asked').textContent = text;
  document.title = on ? `${text.replace(/\s+/g, ' ').slice(0, 70)} · Quod` : 'Quod';
  if (!on) { now = null; reading.replaceChildren(); page.replaceChildren(); button(); earlier(); return; }
  const key = `${day()} ${text}`, old = seen.get(key);
  now = old || { key, text, page: null, cards: [], done: false, sent: 0, ms: 0 };
  if (old) { show(); old.cards.forEach(add); finish(); if (!fresh) scrollTo(0, old.scroll || 0); }
  else if (engine.module) compute();
  else { page.replaceChildren(pending('This is answered as soon as the engine is loaded.')); reading.replaceChildren(); }
  if (fresh) scrollTo(0, 0);
}
const pending = text => el('p', { className: 'pending' }, text);
function compute() {
  const me = now;
  me.sent = me.heard = performance.now();
  engine.send({ kind: 'ask', text: me.text, ...who() }, r => {
    if (now !== me) return true;
    me.heard = performance.now();
    if ('waiting' in r) { me.waiting = r.waiting; me.sent = me.heard; me.cards = []; return false; }
    if (r.crash) {
      me.missing = r.missing;
      me.why = r.missing ? r.crash : 'This question needed more room than the engine has.';
      engine.stop({});
      finish();
      return true;
    }
    if (r.out) { me.page = r.out; me.ms = r.ms; show(); if (r.out.more) return false; finish(); return true; }
    if (r.card) { me.cards.push(r.card); add(r.card); }
    if (r.done) finish();
    return !!r.done;
  });
  // The last page stays for a moment, because most answers are there before anybody could read "Working"
  let told = false;
  clock = setInterval(() => {
    button();
    const s = (performance.now() - me.sent) / 1000, quiet = (performance.now() - me.heard) / 1000;
    if (!me.waiting && quiet > (me.page ? NEXT : FIRST)) { stop(`Stopped after ${Math.round(quiet)} seconds.`); return; }
    if (s < 0.2) return;
    const text = `${me.waiting ? 'Loading more of the engine' : me.page ? 'More is being worked out' : 'Working'}${s < 2 ? '' : `, ${Math.floor(s)} s`}`;
    const p = page.querySelector(':scope > .pending');
    if (!me.page && (!p || page.firstChild !== p)) { page.replaceChildren(pending(text)); reading.replaceChildren(); } else if (p) p.textContent = text;
    if (s > 1.5 && !told && !me.page) { told = true; say('Working'); }
  }, 100);
}
function stop(why) {
  now.why = why;
  engine.stop({});
  finish();
}
const TAIL = ['code', 'links'];
// A bare number is no code worth a part of its own; the result still opens in the notebook
/** The page is as complete as it gets. What leads elsewhere comes last, once nothing more is put above it. */
function finish() {
  clearInterval(clock);
  now.done = true;
  page.querySelector(':scope > .pending')?.remove();
  if (!now.page) {
    page.replaceChildren(trouble(now.why || 'Nothing came back.', [], now.missing ? '' : 'Ask for less at once, or try it with smaller numbers.'));
    say(now.why);
  } else {
    [...now.page.cards, ...now.cards].filter(c => TAIL.includes(c.kind) && !(c.code && /^[-\d/.]+$/.test(c.code))).reverse().forEach(place);
    if (now.why) page.append(el('p', { className: 'pending' }, `${now.why} The rest of this page was not computed.`));
    seen.delete(now.key);
    if (!now.why) seen.set(now.key, now);
    if (seen.size > 30) seen.delete(seen.keys().next().value);
    if (!now.page.problem) remember(now.text);
  }
  button();
}
let saying = 0;
const say = t => { clearTimeout(saying); saying = setTimeout(() => { $('#say').textContent = t; }, 150); };

// ---------- how it was read ----------
function readAs(r) {
  const out = el('span', { className: 'said' }, r.say.map(x => typeof x === 'string' ? prose(x, r.area) : inline(x)));
  return el('p', {}, 'Read as ', out, r.area && r.area !== 'mathematics' ? ` (${r.area})` : null);
}
function showReading(p) {
  if (!p || p.problem) { reading.replaceChildren(); return; }
  const r = p.reading, more = [];
  for (const c of r.corrected) more.push(el('p', {}, '“', el('s', {}, c.from), '” was read as “', el('b', { className: 'said' }, c.to), '”.'));
  for (const c of r.conventions) more.push(el('p', {}, prose(sentence(c), r.area)));
  if (r.others.length) more.push(el('p', {}, 'It could also mean ', r.others.flatMap((l, k) => [k ? ' or ' : null, ask(prose(l.text), l.query)]), '.'));
  reading.replaceChildren(readAs(r), ...more);
}

// ---------- parts of a page ----------
function part(title, id, tools, ...body) {
  const h = el('h2', {}, title);
  const head = el('header', {}, h);
  tools = tools.filter(Boolean);
  if (tools.length) { const t = el('div', { className: 'tools' }, tools); t.setAttribute('role', 'group'); t.setAttribute('aria-label', `${title}: copy and open`); head.append(t); }
  return el('section', { className: 'part', id: `part-${id}` }, head, el('div', { className: 'body' }, body));
}
const copy = (label, text, name) => {
  if (!text) return null;
  const b = el('button', { type: 'button', textContent: label });
  if (name) b.setAttribute('aria-label', name);
  b.onclick = async () => {
    let ok = true;
    try { await navigator.clipboard.writeText(text); } catch { ok = false; }
    b.textContent = ok ? 'Copied' : 'Not allowed here';
    say(b.textContent);
    setTimeout(() => { b.textContent = label; }, 1400);
  };
  return b;
};
const notebook = code => el('a', { href: `notebook.html#code=${encodeURIComponent(code)}` }, 'Open in notebook');
const wide = (n, name) => {
  // A part that scrolls sideways must be reachable without a mouse
  const w = el('div', { className: 'wide' }, n);
  w.dataset.name = name;
  return w;
};
const reach = root => root.querySelectorAll('.wide').forEach(w => {
  const over = w.scrollWidth > w.clientWidth + 1;
  if (over) { w.tabIndex = 0; w.setAttribute('role', 'group'); w.setAttribute('aria-label', w.dataset.name); } else for (const a of ['tabindex', 'role', 'aria-label']) w.removeAttribute(a);
});
/** A wide formula is set smaller before it has to scroll. */
function fit(n) {
  n.style.fontSize = '';
  let px = parseFloat(getComputedStyle(n).fontSize);
  while (n.parentNode.scrollWidth > n.parentNode.clientWidth + 1 && px > 17) n.style.fontSize = `${--px}px`;
}
const settle = root => { root.querySelectorAll('.result').forEach(fit); reach(root); };
let settling = 0;
addEventListener('resize', () => { cancelAnimationFrame(settling); settling = requestAnimationFrame(() => { grow(); settle(page); }); });

function show() {
  const p = now.page, a = p.answer;
  showReading(p);
  if (p.problem) {
    page.replaceChildren(trouble(p.problem.message, p.problem.nearest, ''));
    say(p.problem.message);
    return;
  }
  const code = p.cards.find(c => c.kind === 'code');
  page.replaceChildren();
  // A picture is its own answer
  if (a && a.lines.length) page.append(result(p, a, code && code.code));
  p.cards.filter(c => !TAIL.includes(c.kind)).forEach(place);
  if (p.more) page.append(pending(''));
  settle(page);
  say(a && a.lines.length ? `${a.title}: ${a.lines.map(l => l.text).join(', ')}. ${GRADES[a.grade] || ''}` : 'The picture is drawn.');
}
function result(p, a, code) {
  const area = p.reading.area, long = a.lines.some(l => l.text.length > 46 && (!l.mathml || /^-?[\d.]+$/.test(l.text)));
  const lines = a.lines.map((l, k) => el('div', { className: k && a.lines.length === 2 && !l.mathml ? 'small' : '' }, piece(l, area), k === 0 && a.unit && !l.mathml ? ` ${a.unit}` : ''));
  const box = el('div', { className: `result${long ? ' long' : a.lines.length > 4 ? ' many' : ''}` }, lines);
  const text = a.lines.map(l => l.text).join('\n') + (a.unit ? ` ${a.unit}` : ''), tex = a.lines.every(l => l.tex) && a.lines.map(l => l.tex).join(' \\\\ ');
  const g = GRADES[a.grade];
  return part(a.title || 'Result', 'result', [
    copy('Copy', text + (a.decimal ? `\n${a.decimal}` : ''), 'Copy the result as text'), copy('LaTeX', tex, 'Copy the result as LaTeX'),
    copy('Link', location.href, 'Copy a link to this page'), code && notebook(code),
  ],
  wide(box, a.title),
  a.decimal && !a.lines.some(l => l.text.replace(/,/g, '').startsWith(a.decimal)) ? el('p', { className: 'also' }, `${a.decimal.replace(/\D/g, '').length < 10 ? '=' : '≈'} ${a.decimal}`) : null,
  a.conditions.length ? el('p', { className: 'when' }, el('span', { className: 'dim' }, 'This holds when'), a.conditions.flatMap((c, k) => [k ? el('span', { className: 'dim' }, 'and') : null, inline(c)])) : null,
  g ? el('p', { className: `grade ${a.grade}` }, el('i', { className: `mark ${a.grade}`, ariaHidden: 'true' }), el('span', {}, el('a', { href: 'credits.html#marks', title: 'What the marks mean' }, g), '. ', prose(sentence(a.reason))))
    : a.reason ? el('p', { className: 'grade' }, el('span'), el('span', {}, prose(sentence(a.reason)))) : null);
}
function trouble(text, nearest, hint) {
  return el('section', { className: 'part trouble', id: 'part-problem' }, el('header', {}, el('h2', {}, 'No answer')), el('div', { className: 'body' }, el('p', {}, text),
    nearest.length ? el('div', { className: 'notes' }, el('span', { className: 'dim' }, 'These work:'), el('ul', { className: 'links' }, nearest.map(l => el('li', {}, ask(l.text, l.query))))) : null,
    hint ? el('div', { className: 'notes dim' }, hint) : null));
}
/** Add a card at the end, above the line that says more is coming. */
function add(c) { if (!TAIL.includes(c.kind)) place(c); }
function place(c) {
  const make = CARDS[c.kind];
  // The picture lists its notable points itself
  if (!make || c.id === 'features') return;
  const node = part(c.title, c.id, ...make(c, now.page.reading.area));
  const p = page.querySelector(':scope > .pending');
  if (p) p.before(node); else page.append(node);
  if (c.kind === 'plot' || c.kind === 'bars') picture(node.querySelector('.body'), c);
  settle(node);
}
const plainRows = rows => rows.map(r => r.join('\t')).join('\n');
const table = (head, rows, area) => {
  // The unit is said once, at the top
  head.forEach((h, k) => { if (h && rows.every(r => (r[k] || '').endsWith(` ${h}`))) rows = rows.map(r => r.map((c, i) => i === k ? c.slice(0, -h.length - 1) : c)); });
  const number = head.map((_, k) => rows.length > 0 && rows.every(r => /^[−-]?[\d.,]+%?$/.test((r[k] || '').trim())));
  return el('table', {},
    head.some(Boolean) ? el('thead', {}, el('tr', {}, head.map((h, k) => el('th', { scope: 'col', className: number[k] ? 'right' : '' }, prose(h, area))))) : null,
    el('tbody', {}, rows.map(r => el('tr', {}, r.map((c, k) => el('td', { className: number[k] ? 'right' : '' }, prose(c, area)))))));
};
/** Each kind of card gives its tools and then its body. */
const CARDS = {
  plot: c => [[
    svgButton(c), c.scene.source ? copy('Code', c.scene.source, 'Copy the code of this picture') : null, /^Plot\[/.test(c.scene.source) ? notebook(c.scene.source) : null]],
  bars: () => [[]],
  steps(c) {
    const list = [], text = [];
    const walk = (s, deep) => {
      const say = s.say.map(x => typeof x === 'string' ? prose(x) : inline(x));
      list.push(el('li', { className: deep ? 'in' : '' }, el('div', {},
        el('p', { className: 'say' }, say, s.checked ? el('i', { className: 'mark proved', title: 'Checked on its own' }, el('span', { className: 'sr' }, 'Checked on its own')) : null),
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
      all.textContent = open === list.length ? 'Hide the steps' : `Show all ${list.length}`;
      reach(ol);
    };
    next.onclick = () => { set(open + 1); if (next.hidden) all.focus(); };
    all.onclick = () => set(open === list.length ? 0 : list.length);
    // Two steps are short enough to be read at once, and somebody who asks for steps wants them
    const buttons = list.length > 2 ? el('div', { className: 'more-steps' }, next, all) : null;
    set(!buttons || /\bsteps?\b/i.test(now.text) ? list.length : 0);
    return [[copy('Copy', text.join('\n'), 'Copy the steps as text')], ol, buttons];
  },
  rows: (c, area) => [
    [copy('Copy', plainRows(c.rows.map(r => [r.label, r.value.text])), `Copy ${c.title} as text`)],
    el('dl', { className: 'rows' }, c.rows.map(r => el('div', {},
      el('dt', {}, mark(r.grade), r.query ? ask(prose(r.label), r.query) : el('span', {}, prose(r.label))),
      el('dd', {}, wide(piece(r.value, area), r.label)))))],
  table: (c, area) => [[copy('Copy', plainRows([c.head, ...c.rows]), `Copy ${c.title} as text`)], wide(table(c.head, c.rows, area), c.title)],
  notes: (c, area) => [[], el('div', { className: 'notes' }, c.notes.map(n => el('p', {}, prose(sentence(n), area))))],
  links: c => [[], el('ul', { className: 'links' }, c.links.map(l => el('li', {}, ask(l.text, l.query))))],
  code: c => [[copy('Copy', c.code, 'Copy the code'), notebook(c.code)], el('pre', {}, c.code)],
  sources(c, area) {
    const by = new Map();
    for (const s of c.sources) { const k = s.source + s.url; if (!by.has(k)) by.set(k, []); by.get(k).push(s); }
    return [[el('a', { href: 'credits.html' }, 'All sources')], el('div', { className: 'sources' }, [...by.values()].map(v => el('div', {},
      el('p', { className: 'claims' }, prose(v.map(s => `${s.claim}: ${s.value}${s.valid ? ` (${s.valid})` : ''}`).join('; '), area)),
      el('p', {}, /^https?:/.test(v[0].url) ? el('a', { href: v[0].url, rel: 'noopener noreferrer' }, v[0].source) : v[0].source, `. ${sentence(v[0].licence)} Retrieved ${v[0].retrieved}.`))))];
  },
  working(c) {
    const STATUS = { follows: 'proved', checked: 'checked', conditional: 'estimate', 'cannot-tell': 'unverified', breaks: 'breaks' };
    const WORD = { given: 'Start', follows: 'Follows', checked: 'Tested', conditional: 'Holds under a condition', 'cannot-tell': 'Not settled', breaks: 'Does not follow' };
    return [[], el('ol', { className: 'working' }, c.report.lines.map(l => el('li', { className: l.status },
      el('span', { className: 'n' }, String(l.number)), STATUS[l.status] ? el('i', { className: `mark ${STATUS[l.status]}`, ariaHidden: 'true' }) : el('span'),
      el('div', {}, el('span', { className: 'src' }, l.source), l.checks.filter(k => k.status !== 'prose').map(k => el('p', {}, el('strong', {}, WORD[k.status] || ''), '. ', prose(k.why),
        k.when.length && k.status !== 'conditional' ? [' Holds when ', prose(k.when.join(' and ')), '.'] : null, k.caution ? [' ', prose(k.caution)] : null, k.slip ? [' ', prose(`${k.slip.name}: ${k.slip.note} ${k.slip.hint}`)] : null)))))),
    c.report.readings.length ? el('div', { className: 'notes dim' }, c.report.readings.map(r => el('p', {}, prose(sentence(r))))) : null];
  },
  'number-line': c => [[], numberLine(c.spans)],
  drawing: c => [[], ...drawing(c)],
};

// ---------- pictures ----------
const save = (blob, name) => { const a = el('a', { href: URL.createObjectURL(blob), download: name }); a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 5000); };
const draw = msg => new Promise((ok, no) => {
  if (busy() && now.page == null) { no(Error('the engine is busy')); return; }
  engine.send({ kind: 'plot', ...msg }, r => { if (r.scene || r.svg) ok(r); else no(Error(r.error || 'it was stopped')); return true; });
});
const pictures = new WeakMap(); // the open view of each picture, for saving what is seen
function svgButton(c) {
  if (!c.scene.source) return null;
  const b = el('button', { type: 'button', textContent: 'SVG', title: 'Save as an SVG drawing' });
  b.setAttribute('aria-label', 'Save this picture as an SVG drawing');
  b.onclick = async () => {
    const v = c.scene.dim === 2 && pictures.get(c)?.view;
    try { save(new Blob([(await draw({ source: c.scene.source, box: v ? [...v.x, ...v.y, 720, 460] : [720, 460], svg: true })).svg], { type: 'image/svg+xml' }), 'quod-plot.svg'); }
    catch (e) { say(`The drawing could not be saved: ${e.message}`); }
  };
  return b;
}
const readable = s => ({ ...s, legend: s.legend.map(([c, n]) => [c, human(n.replace(/[\s+*/(-]*\w*(\.\.\.|…)$/, ' …'))]), ...s.features && { features: s.features.map(f => ({ ...f, text: human(f.text) })) } });
function picture(host, c) {
  const scene = c.kind === 'bars' ? columns(c) : c.scene;
  pictures.set(c, QuodPlot.mount(host, readable(scene), c.kind === 'plot' && scene.source ? { resample: async b => readable((await draw({ source: scene.source, box: [...b.x, ...b.y, b.width, b.height] })).scene) } : {}));
}
/** A drawing from an area. What can be pulled is worked out again by the engine for every place, so the picture never shows
    something that was not computed. The markup is our own, like the formulas. */
function drawing(c) {
  const box = el('div', { className: 'drawing' }), told = el('p', { className: 'dim' }), at = {};
  told.setAttribute('role', 'status');
  let held = null, asked = null, waiting = false; // the handle in the hand, the last place that was wanted, a question under way
  const fill = card => {
    c = card;
    box.innerHTML = c.svg;
    box.querySelectorAll('[data-handle]').forEach(h => {
      const k = +h.dataset.handle;
      at[k] = [+h.getAttribute('cx'), +h.getAttribute('cy')];
      for (const [n, v] of [['tabindex', '0'], ['role', 'button'], ['aria-label', 'A point that can be moved with the arrow keys']]) h.setAttribute(n, v);
      if (k === held) h.classList.add('held');
    });
  };
  const pull = (k, to) => {
    asked = [k, to];
    if (waiting || busy()) return;
    waiting = true;
    const [handle, place] = asked, source = c.source, keys = document.activeElement?.dataset?.handle;
    asked = null;
    engine.send({ kind: 'pull', source, handle, at: place }, r => {
      waiting = false;
      if (r.card) {
        fill(r.card);
        if (keys != null) box.querySelector(`[data-handle="${keys}"]`)?.focus({ preventScroll: true });
        told.replaceChildren('Now: ', prose(r.reading), '. ', ask('Everything about this', r.query));
      } else if (r.error) told.textContent = sentence(r.error);
      if (asked) pull(...asked);
      return true;
    });
  };
  const place = e => { const s = box.firstElementChild, p = new DOMPoint(e.clientX, e.clientY).matrixTransform(s.getScreenCTM().inverse()); return [p.x, p.y]; };
  box.addEventListener('pointerdown', e => {
    const h = e.target.closest('[data-handle]');
    if (!h) return;
    e.preventDefault();
    h.focus({ preventScroll: true });
    held = +h.dataset.handle;
    // The box stays while the drawing in it is replaced
    box.setPointerCapture(e.pointerId);
  });
  box.addEventListener('pointermove', e => { if (held != null) pull(held, place(e)); });
  for (const n of ['pointerup', 'pointercancel']) box.addEventListener(n, () => { held = null; });
  box.addEventListener('keydown', e => {
    const h = e.target.closest('[data-handle]'), d = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key];
    if (!h || !d) return;
    e.preventDefault();
    const k = +h.dataset.handle, far = e.shiftKey ? 32 : 8;
    pull(k, at[k].map((x, j) => x + d[j] * far));
  });
  fill(c);
  if (c.handles) told.textContent = c.handles > 1 ? 'Drag the round points.' : 'Drag the round point.';
  return [box, c.handles ? told : null];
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
  const NS = 'http://www.w3.org/2000/svg', W = page.clientWidth < 500 ? 360 : 640, L = 40, y = 26;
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

// ---------- earlier questions ----------
const list = () => { try { return JSON.parse(keep.get('quod.asked')) || []; } catch { return []; } };
function remember(text) {
  if (text.length < 400) keep.set('quod.asked', JSON.stringify([text, ...list().filter(t => t !== text)].slice(0, 24)));
  earlier();
}
function earlier() {
  const l = list().filter(t => typeof t === 'string');
  $('#earlier').hidden = !l.length;
  $('#earlier ul').replaceChildren(...l.map(t => { const a = ask(t, t, { title: t }); if (now && now.text === t) a.setAttribute('aria-current', 'page'); return el('li', {}, a); }));
}
$('#forget').onclick = () => { keep.set('quod.asked', '[]'); earlier(); q.focus(); };

// ---------- start ----------
$('#theme').value = keep.get('quod.theme') || '';
$('#theme').onchange = e => { keep.set('quod.theme', e.target.value); dispatchEvent(new Event('quod-theme')); };
addEventListener('click', e => { if (e.target.closest?.('a[href^="#q="]')) onward = true; });
addEventListener('hashchange', route);
history.scrollRestoration = 'manual';
earlier();
route();
if (!now && !matchMedia('(hover: none)').matches) q.focus();
const tell = text => { note.textContent = text; note.hidden = !text; };
(async () => {
  const t0 = performance.now(), mb = n => (n / 1e6).toFixed(1);
  try {
    await engine.load((got, all) => { if (performance.now() - t0 > 700) { if (!note.textContent) say('Loading the engine'); tell(`Loading the engine, ${mb(got)}${all ? ` of ${mb(all)}` : ''} MB. You can type already.`); } });
  } catch (e) {
    tell(navigator.onLine ? `The engine could not be loaded. ${e.message} Reload the page to try again.` : 'There is no connection, and this device has no copy of the engine yet.');
    if (now) page.replaceChildren();
    return;
  }
  tell('');
  document.documentElement.dataset.ready = 'yes';
  if (now) compute(); else peek();
  engine.more().catch(() => { /* asked for again when it is needed */ });
  // Only now, so that the copy for offline use comes from what was just loaded
  if (navigator.serviceWorker && isSecureContext) navigator.serviceWorker.register('sw.js').catch(() => { /* it works without */ });
})();
