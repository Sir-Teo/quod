// The Ask page. One question at a time: the address holds it, a worker computes it, the page shows it.
// The form of what the worker sends is described in docs/ASK.md.
'use strict';
const $ = s => document.querySelector(s);
// What cards.js needs to know from this page
const { el, math, prose, piece, inline, sentence, because, GRADES, copy, wide, reach, broken, whole, CARDS, picture, turned, lent } = QuodCards({
  ask: (text, q) => ask(text, q),
  more: r => ask('Everything about this', r.query),
  open: code => notebook(code),
  say: t => say(t),
  turn: msg => busy() ? Promise.resolve(null) : engine.reply({ kind: 'turn', text: turned(msg) }),
  pull: msg => busy() ? Promise.resolve(null) : engine.reply({ kind: 'pull', ...msg }),
  draw: async msg => {
    if (busy() && now.page == null) throw Error('the engine is busy');
    const r = await engine.reply({ kind: 'plot', ...msg });
    if (!r.scene && !r.svg) throw Error(r.error || 'it was stopped');
    return r;
  },
  value: code => busy() ? Promise.resolve(null) : engine.reply({ kind: 'value', code }).then(r => r.value ?? null),
  rules: 'docs/rule/',
  width: () => page.clientWidth,
  wants: () => /\bsteps?\b/i.test(now.text),
});
const keep = {
  get(k) { try { return localStorage.getItem(k); } catch { return null; } },
  set(k, v) { try { localStorage.setItem(k, v); } catch { /* storage is off */ } },
};
const link = q => `#q=${encodeURIComponent(q)}`;
const ask = (text, q, props) => el('a', { href: link(q), ...props }, text);

// ---------- the engine ----------
const engine = QuodEngine();
const day = () => { const d = new Date(), two = n => String(n).padStart(2, '0'); return `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())}`; };
const who = () => ({ today: day(), locale: navigator.language || '' });

// ---------- the box ----------
const q = $('#q'), go = $('#go'), page = $('#page'), start = $('#start'), reading = $('#reading'), note = $('#note');
const tell = text => { note.textContent = text; note.hidden = !text; };
const touch = matchMedia('(hover: none)');
const grow = () => { $('#clear').hidden = !q.value; q.style.height = 'auto'; q.style.height = `${q.scrollHeight + 2}px`; };
/** While the question is another one, the answer below it is that to the old one. */
const older = () => page.classList.toggle('old', !!now && q.value.trim() !== now.text);
let typing = 0, peeking = false;
q.addEventListener('input', () => { grow(); older(); button(); clearTimeout(typing); typing = setTimeout(peek, 70); });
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
  if (touch.matches) q.blur(); // the keyboard would cover the answer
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
const button = () => {
  const late = stoppable() && performance.now() - now.sent > 300, s = late && q.value.trim() === now.text;
  go.lastChild.textContent = s ? 'Stop' : 'Compute';
  go.classList.toggle('stop', s);
  $('#ask').classList.toggle('busy', late);
};
// The row above the keyboard of a phone. An empty box is offered beginnings, one with a text the signs that such a keyboard hides
const put = (a, z = '') => {
  const s = q.selectionStart, in_ = q.value.slice(s, q.selectionEnd);
  q.focus({ preventScroll: true });
  q.setRangeText(a + in_ + z, s, q.selectionEnd, 'end');
  if (z) q.setSelectionRange(s + a.length, s + a.length + in_.length);
  q.dispatchEvent(new Event('input'));
};
const SIGNS = [['^', 'Power'], ['( )', 'Parentheses', '(', ')'], ['√', 'Square root', '√(', ')'], ['π', 'Pi'], ['/', 'Divided by'], ['=', 'Equals'], ['+', 'Plus'], ['−', 'Minus', '-'], ['×', 'Times'], ['<', 'Less than'], ['>', 'Greater than'], ['≤', 'At most'], ['≥', 'At least'], ['∞', 'Infinity'], ['|x|', 'Absolute value', '|', '|'], ['°', 'Degrees'], ['θ', 'Theta'], ['!', 'Factorial'], ['[ ]', 'Square brackets', '[', ']']];
const STARTS = ['solve', 'plot', 'integrate', 'derivative of', 'simplify', 'factor', 'limit of', 'steps of', 'convert'];
if (touch.matches) {
  const key = (face, name, a = face, z) => { const b = el('button', { type: 'button', onclick: () => put(a, z) }, face); b.setAttribute('aria-label', name); return b; };
  const signs = SIGNS.map(s => key(...s)), starts = STARTS.map(w => Object.assign(key(w, w, `${w} `), { className: 'word' })), strip = $('#pad > div');
  let empty = null;
  const turn = () => { if (empty !== (empty = !q.value)) { strip.replaceChildren(...empty ? starts : signs); strip.scrollLeft = 0; } };
  turn();
  q.addEventListener('input', turn);
  q.addEventListener('focus', turn);
  q.addEventListener('blur', () => { q.scrollTop = 0; });
  $('#pad').addEventListener('pointerdown', e => e.preventDefault()); // the keyboard stays
  // An iPhone lays its keyboard over the page
  const view = visualViewport, above = () => document.documentElement.style.setProperty('--keyboard', `${view.scale > 1.01 ? 0 : Math.max(0, Math.round(innerHeight - view.height - view.offsetTop))}px`);
  for (const t of ['resize', 'scroll']) view?.addEventListener(t, above);
}
$('#line').onclick = () => put('\n');
$('#skip').onclick = () => (now ? $('#asked') : start).focus();
$('#clear').onclick = () => { q.value = ''; q.dispatchEvent(new Event('input')); q.focus(); };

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
  const on = !!text, at = document.activeElement, box = $('#ask').getBoundingClientRect().top;
  $('#asked').hidden = !on;
  // What was followed goes away with its page. Who came there with the keyboard goes on at the answer
  if (on && at.closest('#start, #page, #earlier')) $('#asked').focus({ preventScroll: true });
  start.hidden = $('#hello').hidden = on;
  page.hidden = !on;
  $('#asked').textContent = text;
  document.title = on ? `${text.replace(/\s+/g, ' ').slice(0, 70)} · Quod` : 'Quod';
  if (!on) { now = null; reading.replaceChildren(); page.replaceChildren(); button(); earlier(); return; }
  const key = `${day()} ${text}`, old = seen.get(key);
  now = old || { key, text, page: null, cards: [], done: false, sent: 0, ms: 0 };
  if (old) { show(); old.cards.forEach(add); finish(); if (!fresh) scrollTo(0, old.scroll || 0); }
  else if (engine.module) compute();
  else { page.replaceChildren(pending('This is answered as soon as the engine is loaded.')); reading.replaceChildren(); }
  showNames();
  older();
  if (fresh) scrollTo(0, 0);
  // The headline goes and the box moves up: it glides there, so that the eye keeps it
  const by = box - $('#ask').getBoundingClientRect().top;
  if (fresh && by > 0 && by < innerHeight && !matchMedia('(prefers-reduced-motion: reduce)').matches) for (const n of [$('#ask'), $('main')]) n.animate([{ transform: `translateY(${by}px)` }, {}], { duration: 160, easing: 'ease-out' });
}
const pending = text => el('p', { className: 'pending' }, text);
function compute() {
  const me = now;
  clearInterval(clock);
  me.sent = me.heard = performance.now();
  engine.send({ kind: 'ask', text: me.whole || me.text, ...who() }, r => {
    if (now !== me) return true;
    me.heard = performance.now();
    if ('waiting' in r) { me.waiting = r.waiting; me.fetched ||= r.waiting; return false; }
    if (r.crash) {
      me.missing = r.missing;
      me.why = r.missing ? r.crash : 'This question needed more room than the engine has.';
      engine.stop({});
      finish();
      return true;
    }
    // Not understood, but it has a name in it that an earlier question gave to a value: once more with that
    if (r.out && r.out.problem && !me.whole && named(me.text)) { me.first = r.out; me.whole = named(me.text); compute(); return true; }
    if (r.out && r.out.problem && me.first) { r.out = me.first; me.whole = ''; }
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
    const text = `${me.page ? 'More is being worked out' : me.fetched ? 'Loading what this question needs' : 'Working'}${s < 2 ? '' : `, ${Math.floor(s)} s`}`;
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
    if (!now.why && !now.page.problem) page.append(report(now.whole || now.text));
    if (now.why) page.append(el('p', { className: 'pending' }, `${now.why} The rest of this page was not computed.`));
    seen.delete(now.key);
    // What time it was is not kept: it grows old
    if (!now.why && !JSON.stringify(now.page).includes('Asked on ')) seen.set(now.key, now);
    if (seen.size > 30) seen.delete(seen.keys().next().value);
    // The address holds the values too, so that it gives the same page to everybody
    if (now.whole) history.replaceState(null, '', link(now.whole));
    if (!now.page.problem) { keepNames(now.page); remember(now.whole || now.text); }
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
/** Things to do that open below a button. One menu at a time; it closes with Escape, with a click elsewhere and after a choice. */
function menu(name, all) {
  const s = el('summary', { title: 'More' }, el('i', { ariaHidden: 'true' }));
  s.setAttribute('aria-label', name);
  const d = el('details', { className: 'menu' }, s, el('div', {}, all)), close = () => { if (d.contains(document.activeElement)) s.focus(); d.open = false; };
  d.addEventListener('toggle', () => {
    if (!d.open) return;
    const at = d.getBoundingClientRect(), list = d.lastChild;
    list.classList.toggle('left', at.left + list.offsetWidth > innerWidth - 8);
    list.classList.toggle('up', at.bottom + list.offsetHeight > innerHeight - 8 && at.top > list.offsetHeight + $('#ask').offsetHeight);
  });
  d.addEventListener('focusout', e => { if (e.relatedTarget && !d.contains(e.relatedTarget)) d.open = false; });
  d.addEventListener('keydown', e => {
    const by = { ArrowDown: 1, ArrowUp: -1 }[e.key], items = [...d.lastChild.children];
    if (!by || !d.open) return;
    e.preventDefault();
    items[(items.indexOf(document.activeElement) + (document.activeElement === s && by < 0 ? 0 : by) + items.length) % items.length].focus();
  });
  // "Copied" is read before it goes
  d.lastChild.addEventListener('click', () => setTimeout(close, 900));
  return d;
}
const COPY = '<svg viewBox="0 0 20 20" aria-hidden="true"><rect x="7" y="7" width="9.5" height="9.5" rx="2"/><path d="M13 7V5.5a2 2 0 0 0-2-2H5.5a2 2 0 0 0-2 2V11a2 2 0 0 0 2 2H7"/></svg>';
const shut = but => document.querySelectorAll('.menu[open]').forEach(d => { if (!d.contains(but)) d.open = false; });
addEventListener('click', e => shut(e.target));
addEventListener('keydown', e => { const d = e.key === 'Escape' && document.querySelector('.menu[open]'); if (d) { d.open = false; d.firstChild.focus(); } });
function part(title, id, tools, ...body) {
  const h = el('h2', {}, title);
  const head = el('header', {}, h);
  tools = tools.filter(Boolean);
  // What is wanted most often stands there, everything else waits behind one button
  if (tools.length) {
    const first = tools[0].textContent === 'Copy' || tools.length === 1 ? [tools.shift()] : [];
    if (first[0]?.textContent === 'Copy') { first[0].className = 'icon'; first[0].title = 'Copy'; first[0].innerHTML = COPY; }
    const t = el('div', { className: 'tools' }, first, tools.length ? menu(`${title}: more to copy and open`, tools) : null);
    t.setAttribute('role', 'group');
    t.setAttribute('aria-label', `${title}: copy and open`);
    head.append(t);
  }
  // An answer may have several tables: the first has the short address
  const at = k => `part-${id}${k > 1 ? `-${k}` : ''}`;
  let k = 1;
  while (document.getElementById(at(k))) k++;
  return el('section', { className: 'part', id: at(k) }, head, el('div', { className: 'body' }, body));
}
const notebook = code => el('a', { href: `notebook.html#code=${encodeURIComponent(code)}` }, 'Open in notebook');
/** A wide formula is set smaller before it has to scroll. */
function fit(n) {
  n.style.fontSize = '';
  whole(n);
  const w = n.parentNode, over = () => w.scrollWidth > w.clientWidth + 1;
  let px = parseFloat(getComputedStyle(n).fontSize);
  while (over() && px > 20) n.style.fontSize = `${--px}px`;
  if (over()) n.querySelectorAll('.m').forEach(broken);
  while (over() && px > 17) n.style.fontSize = `${--px}px`;
}
addEventListener('beforeprint', () => page.querySelectorAll('.result .m, .eq .m').forEach(broken)); // what fits stays in one line
addEventListener('afterprint', () => settle(page));
const settle = root => { root.querySelectorAll('.result').forEach(fit); reach(root); };
let settling = 0;
addEventListener('resize', () => { cancelAnimationFrame(settling); settling = requestAnimationFrame(() => { grow(); settle(page); }); });

function show() {
  const p = now.page, a = p.answer;
  showReading(p);
  if (p.problem) {
    page.replaceChildren(trouble(p.problem.message, p.problem.nearest, ''));
    // How a story was read, where that is the reason
    p.cards.filter(c => c.id === 'readings').forEach(place);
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
    touch.matches && navigator.share ? el('button', { type: 'button', onclick: () => navigator.share({ title: document.title, url: location.href }).catch(() => { /* changed their mind */ }) }, 'Share')
      : copy('Link', () => location.href, 'Copy a link to this page'), code && notebook(code),
  ],
  wide(box, a.title),
  a.decimal && !a.lines.some(l => l.text.replace(/,/g, '').startsWith(a.decimal)) ? el('p', { className: 'also' }, `${a.ends ? '=' : '≈'} ${a.decimal}`) : null,
  a.conditions.length ? el('p', { className: 'when' }, el('span', { className: 'dim' }, 'This holds when'), a.conditions.flatMap((c, k) => [k ? el('span', { className: 'dim' }, 'and') : null, inline(c)])) : null,
  g ? el('p', { className: `grade ${a.grade}` }, el('i', { className: `mark ${a.grade}`, ariaHidden: 'true' }), el('span', {}, el('a', { href: 'credits.html#marks', title: 'What the marks mean' }, g), '. ', because(a.reason)))
    : a.reason ? el('p', { className: 'grade' }, el('span', { className: 'whole' }, prose(sentence(a.reason)))) : null);
}
/** Examples that a sentence gives in quotation marks can be asked as they stand. */
function tried(text) {
  const k = text.search(/\b(such as|like|as in) "/i);
  return k < 0 ? [text] : [text.slice(0, k), ...text.slice(k).split(/"([^"]+)"/).map((t, i) => i % 2 ? ask(t, t) : t)];
}
function trouble(text, nearest, hint) {
  // Nothing here is near to it: what can be asked at all
  if (!nearest.length && /^Quod answers questions/.test(text)) nearest = [...document.querySelectorAll('.examples li:nth-child(2) a')].map(a => ({ text: a.textContent, query: new URLSearchParams(a.hash.slice(1)).get('q') }));
  return el('section', { className: 'part trouble', id: 'part-problem' }, el('header', {}, el('h2', {}, 'No answer')), el('div', { className: 'body' }, el('p', {}, tried(text)),
    nearest.length ? el('div', { className: 'notes' }, el('span', { className: 'dim' }, 'These work:'), el('ul', { className: 'tries' }, nearest.map(l => el('li', {}, ask(l.text, l.query))))) : null,
    hint ? el('div', { className: 'notes dim' }, hint) : null));
}
/** Add a card at the end, above the line that says more is coming. */
function add(c) { if (!TAIL.includes(c.kind)) place(c); }
function place(c) {
  const make = CARDS[c.kind];
  // The picture lists its notable points itself
  if (!make || c.id === 'features') return;
  // A page may have several tables
  const like = page.querySelectorAll(`[id^="part-${c.id}"]`).length;
  const node = part(c.title, like ? `${c.id}-${like + 1}` : c.id, ...make(c, now.page.reading.area));
  const p = page.querySelector(':scope > .pending');
  if (p) p.before(node); else page.append(node);
  if (c.kind === 'plot' || c.kind === 'bars') picture(node.querySelector('.body'), c);
  settle(node);
}
/** The whole answer as a file for somebody who wants to check it: reading, result, working, assumptions, sources, code. */
function report(text) {
  const told = el('span', { className: 'dim' });
  told.setAttribute('role', 'status');
  const file = (title, format, mime) => el('button', { type: 'button', textContent: title, onclick: async () => {
    if (busy()) { told.textContent = 'The engine is busy.'; return; }
    told.textContent = '';
    const r = await engine.reply({ kind: 'report', text, format, ...who() });
    if (r.text == null) { told.textContent = r.error || 'It was stopped.'; return; }
    const a = el('a', { href: URL.createObjectURL(new Blob([r.text], { type: `${mime};charset=utf-8` })), download: `${text.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, '-').replace(/^-|-$/g, '').slice(0, 50) || 'answer'}.${format}` });
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 5000);
  } });
  return el('section', { className: 'save', id: 'part-report', ariaLabel: 'Save this answer' }, el('span', { className: 'as', title: 'How it was read, the result, the working, what was assumed, and the sources' }, 'Save as'),
    file('Web page', 'html', 'text/html'), file('Markdown', 'md', 'text/markdown'), file('LaTeX', 'tex', 'text/x-tex'), file('Notebook', 'quod', 'text/plain'), told);
}
// ---------- earlier questions ----------
const list = () => { try { return JSON.parse(keep.get('quod.asked')) || []; } catch { return []; } };
function remember(text) {
  if (text.length < 400) keep.set('quod.asked', JSON.stringify([text, ...list().filter(t => t !== text)].slice(0, 24)));
  earlier();
}
function earlier() {
  const l = list().filter(t => typeof t === 'string');
  if (l.length) document.documentElement.dataset.again = ''; else delete document.documentElement.dataset.again;
  for (const n of ['#earlier > h2', '#earlier > ul', '#forget']) $(n).hidden = !l.length;
  $('#earlier > ul').replaceChildren(...l.map(t => { const a = ask(t.replace(/\s*\n\s*/g, ', '), t, { title: t }); if (now && (now.whole || now.text) === t) a.setAttribute('aria-current', 'page'); return el('li', {}, a); }));
  showNames();
}
$('#forget').onclick = () => { keep.set('quod.asked', '[]'); earlier(); q.focus(); };

// ---------- files ----------
// A file that somebody chooses, drops or pastes here can be read by the calculations of this page, that one and no other.
// It stays in the memory of this page and is gone when the page is closed.
const MOST = 1 << 26;
const kilo = n => n < 1000 ? `${n} bytes` : n < 1e6 ? `${(n / 1e3).toFixed(0)} kB` : `${(n / 1e6).toFixed(1)} MB`;
async function lend(list) {
  let last = null, told = '';
  for (const f of list) {
    if (f.size > MOST) { tell(`${f.name} has ${kilo(f.size)}, and this page takes files up to ${kilo(MOST)}.`); continue; }
    try {
      const { name, bytes, said } = await lent(f);
      engine.lend(name, bytes);
      last = name;
      told = said || told;
    } catch (e) { tell(e.message); }
  }
  if (!last) return;
  tell(told);
  seen.clear();
  showFiles();
  const text = `open ${last}`;
  onward = true;
  if (location.hash === link(text)) route(); else location.hash = link(text);
}
function showFiles() {
  $('#files').hidden = !engine.files.size;
  $('#files ul').replaceChildren(...[...engine.files].map(([n, b]) => {
    const away = el('button', { type: 'button', title: `Take ${n} back`, onclick: () => { engine.lend(n); seen.clear(); showFiles(); q.focus(); } }, 'Take back');
    away.setAttribute('aria-label', `Take ${n} back`);
    return el('li', {}, ask(n, `open ${n}`), ` ${kilo(b.length)} `, away);
  }));
}
$('#open').onclick = () => $('#file').click();
$('#file').onchange = async e => { const l = [...e.target.files]; e.target.value = ''; await lend(l); };
addEventListener('dragover', e => { if (e.dataTransfer.types.includes('Files')) e.preventDefault(); });
addEventListener('drop', e => { if (e.dataTransfer.files.length) { e.preventDefault(); lend([...e.dataTransfer.files]); } });
// Cells copied from a spreadsheet come as a text and as a picture of it: there the text is meant
addEventListener('paste', e => { const d = e.clipboardData; if (d.files.length && !d.types.includes('text/plain')) { e.preventDefault(); lend([...d.files]); } });

// ---------- names that were given to values ----------
// rent = 900 on one page can be used in the next question. A letter alone is not kept: x is x again.
const names = () => { try { return new Map(JSON.parse(keep.get('quod.names')) || []); } catch { return new Map(); } };
function keepNames(p) {
  const c = p.cards.find(c => c.id === 'names');
  if (!c) return;
  const m = names();
  for (const [n, v] of c.rows) if ([...n].length > 1) { m.delete(n); m.set(n, v); }
  keep.set('quod.names', JSON.stringify([...m].slice(-20)));
  showNames();
}
/** The question with a line in front for every known name in it, or '' if there is none. */
function named(text) {
  const words = new Set(text.split(/[^\p{L}\p{N}_]+/u)), used = [...names()].filter(([n]) => words.has(n) && !new RegExp(`(^|\\n|[,;])\\s*${n}\\s*=`, 'u').test(text));
  return used.length ? [...used.map(([n, v]) => `${n} = ${v}`), text].join('\n') : '';
}
function showNames() {
  const m = now ? [...names()] : [];
  $('#earlier').classList.toggle('again', !now);
  if (now) $('main').append($('#earlier')); else start.before($('#earlier'));
  $('#names').hidden = !m.length;
  $('#names ul').replaceChildren(...m.map(([n, v]) => el('li', {}, `${n} = ${v}`)));
  $('#earlier').hidden = !m.length && !list().length;
}
$('#unname').onclick = () => { keep.set('quod.names', '[]'); showNames(); q.focus(); };

// ---------- start ----------
// The examples: one subject at a time, chosen by its name
{
  const all = [...document.querySelectorAll('.examples section')], bar = el('div', { className: 'tabs' });
  bar.setAttribute('role', 'tablist');
  bar.setAttribute('aria-label', 'Examples');
  const choose = k => all.forEach((s, i) => { s.classList.toggle('on', i === k); bar.children[i].setAttribute('aria-selected', i === k); bar.children[i].tabIndex = i === k ? 0 : -1; });
  all.forEach((s, k) => {
    const h = s.querySelector('h2'), b = el('button', { type: 'button', id: `tab-${k}`, onclick: () => choose(k) }, h.textContent);
    b.setAttribute('role', 'tab');
    s.id = `examples-${k}`;
    b.setAttribute('aria-controls', s.id);
    s.setAttribute('role', 'tabpanel');
    s.setAttribute('aria-labelledby', b.id);
    h.hidden = true;
    bar.append(b);
  });
  bar.onkeydown = e => {
    const to = { ArrowRight: 1, ArrowLeft: -1 }[e.key], k = all.findIndex(s => s.classList.contains('on'));
    const n = to ? (k + to + all.length) % all.length : { Home: 0, End: all.length - 1 }[e.key];
    if (n != null) { e.preventDefault(); choose(n); bar.children[n].focus(); }
  };
  document.querySelector('.examples').prepend(bar);
  choose(0);
}
$('#theme').value = keep.get('quod.theme') || '';
$('#theme').onchange = e => { keep.set('quod.theme', e.target.value); dispatchEvent(new Event('quod-theme')); };
addEventListener('click', e => { if (e.target.closest?.('a[href^="#q="]')) onward = true; });
addEventListener('hashchange', route);
history.scrollRestoration = 'manual';
earlier();
route();
if (!now && !touch.matches) q.focus();
(async () => {
  const t0 = performance.now();
  try {
    await engine.load(far => { if (performance.now() - t0 > 700) { if (!note.textContent) say('Loading the engine'); tell(`Loading the engine, ${far}. You can type already.`); } });
  } catch (e) {
    tell(navigator.onLine ? `The engine could not be loaded. ${e.message} Reload the page to try again.` : 'There is no connection, and this device has no copy of the engine yet.');
    if (now) page.replaceChildren();
    return;
  }
  tell('');
  document.documentElement.dataset.ready = 'yes';
  if (now) compute(); else peek();
  engine.more().catch(() => { /* fetched when it is needed */ });
  // Only now, so that the copy for offline use comes from what was just loaded
  if (navigator.serviceWorker && isSecureContext) navigator.serviceWorker.register('sw.js').catch(() => { /* it works without */ });
})();
