// The documentation: its pages are written by `quod-all docs` and say everything without this script. It makes the examples
// live, finds things, and keeps the colours. The engine is only loaded when somebody runs or changes an example.
'use strict';
{
const DOCS = document.body.dataset.root, WEB = `${DOCS}../`; // the way to the documentation, and to the pages beside it
const DISK = location.protocol === 'file:'; // opened from a disk a page may not start the engine; the links still work
const $ = (s, n = document) => n.querySelector(s), $$ = (s, n = document) => [...n.querySelectorAll(s)];
const el = (tag, props = {}, ...kids) => {
  const n = Object.assign(document.createElement(tag), props);
  n.append(...kids.flat().filter(k => k != null && k !== ''));
  return n;
};
const said = el('div', { className: 'sr' });
said.setAttribute('role', 'status');
document.body.append(said);
const say = t => { said.textContent = t; };
const script = src => new Promise((ok, no) => document.head.append(el('script', { src: WEB + src, onload: ok, onerror: () => no(Error(`${src} is missing`)) })));

// ---------- the engine ----------
// As in app.js: the first half answers most questions, the second one is fetched behind it, and one worker does the work.
const engine = {
  ready: null, module: null, rest: null, coming: null, worker: null, seq: 0, open: new Map(),
  /** Once, with the parts of an answer that cards.js draws. */
  load(tell) {
    return this.ready ??= (async () => {
      const cards = script('plot.js').then(() => script('plot3d.js')).then(() => script('cards.js'));
      const r = await fetch(`${WEB}core.wasm`);
      if (!r.ok) throw Error(r.status === 404 ? 'The engine is missing here. Run scripts/build-web.sh.' : `The server answered ${r.status}.`);
      const all = r.headers.get('content-encoding') ? 0 : +r.headers.get('content-length');
      let got = 0;
      const count = new TransformStream({ transform(c, out) { got += c.length; tell(got, all); out.enqueue(c); } });
      this.module = await WebAssembly.compileStreaming(new Response(r.body.pipeThrough(count), { headers: { 'Content-Type': 'application/wasm' } }));
      await cards;
      this.start();
      this.more().catch(() => { /* asked for again when it is needed */ });
    })().catch(e => { this.ready = null; throw e; });
  },
  more() {
    return this.coming ??= WebAssembly.compileStreaming(fetch(`${WEB}rest.wasm`)).then(m => { this.rest = m; this.worker.postMessage({ rest: m }); }, e => { this.coming = null; throw e; });
  },
  start() {
    const w = this.worker = new Worker(`${WEB}worker.js`);
    w.onmessage = ({ data }) => {
      if (this.worker !== w) return;
      if (data.wait) { this.again(); return; }
      this.open.get(data.id)?.hear(data);
      if (data.crash) this.stop({});
    };
    w.onerror = e => { e.preventDefault(); this.stop({ crash: e.message || 'the worker did not start' }); };
    w.postMessage({ wasm: this.module, rest: this.rest });
  },
  /** A question needs the second half, which is still on its way: everything open is asked once more when it is there. */
  async again() {
    this.worker.terminate();
    this.start();
    const w = this.worker, open = [...this.open];
    try { await this.more(); } catch { this.stop({ crash: 'This needs a part of the engine that could not be loaded. Try again when there is a connection.' }); return; }
    if (this.worker === w) for (const [id, o] of open) w.postMessage({ id, ...o.msg });
  },
  send(msg, hear) {
    const id = ++this.seq;
    this.open.set(id, { msg, hear: data => { if (hear(data)) this.open.delete(id); } });
    this.worker.postMessage({ id, ...msg });
  },
  reply(msg) { return new Promise(ok => this.send(msg, r => { ok(r); return true; })); },
  stop(why) {
    const open = [...this.open.values()];
    this.open.clear();
    this.worker.terminate();
    this.start();
    for (const o of open) o.hear(why);
  },
};
// Beside the notebook an example goes into it, and other pages open next to it
if (self !== top) {
  document.documentElement.classList.add('framed');
  $$('.go a[href*="notebook.html#code"]').forEach(a => { a.textContent = 'Put into the notebook'; });
  document.addEventListener('click', e => {
    const a = e.target.closest('a[href]'), to = a && new URL(a.href);
    if (!a || e.ctrlKey || e.metaKey || e.shiftKey) return;
    if (to.origin === location.origin && to.pathname.endsWith('/notebook.html') && to.hash.startsWith('#code=')) { e.preventDefault(); parent.postMessage({ quod: decodeURIComponent(to.hash.slice(6)) }, location.origin); say('It is in the notebook'); }
    else if (to.origin !== location.origin || !to.pathname.includes('/docs/')) { a.target = '_blank'; a.rel = 'noopener'; }
  });
}
const day = () => { const d = new Date(), two = n => String(n).padStart(2, '0'); return `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())}`; };
const link = q => `${WEB}index.html#q=${encodeURIComponent(q)}`;
let cards = null, width = 560;
const kit = () => cards ??= QuodCards({
  ask: (text, q) => el('a', { href: link(q) }, text),
  more: r => el('a', { href: link(r.query) }, 'Everything about this'),
  open: code => el('a', { href: `${WEB}notebook.html#code=${encodeURIComponent(code)}` }, 'Open in the notebook'),
  say,
  pull: msg => busy ? Promise.resolve(null) : engine.reply({ kind: 'pull', ...msg }),
  draw: async msg => {
    const r = await engine.reply({ kind: 'plot', ...msg });
    if (!r.scene && !r.svg) throw Error(r.error || 'it was stopped');
    return r;
  },
  value: code => busy ? Promise.resolve(null) : engine.reply({ kind: 'value', code }).then(r => r.value ?? null),
  rules: `${DOCS}rule/`,
  width: () => width,
  wants: () => false,
});

// ---------- live examples ----------
let busy = null; // the example that is being worked out
const PICTURES = ['plot', 'bars', 'drawing', 'layout', 'numberline', 'table'], LATER = ['code', 'links', 'sources'];
/** The answer of the program as the page shows it: see show.rs in crates/quod-all, which writes the same. */
function answer(a, area) {
  const { piece, inline, prose, sentence, GRADES, wide } = kit();
  const long = a.lines.some(l => l.text.length > 46 && (!l.mathml || /^-?[\d.]+$/.test(l.text)));
  const box = el('div', { className: `result${long ? ' long' : a.lines.length > 4 ? ' many' : ''}` }, a.lines.map((l, k) => el('div', { className: k && a.lines.length === 2 && !l.mathml ? 'small' : '' }, piece(l, area), k === 0 && a.unit && !l.mathml ? ` ${a.unit}` : '')));
  return [wide(box, a.title),
    a.decimal && !a.lines.some(l => l.text.replace(/,/g, '').startsWith(a.decimal)) ? el('p', { className: 'also' }, `${a.decimal.replace(/\D/g, '').length < 10 ? '=' : '≈'} ${a.decimal}`) : null,
    a.conditions.length ? el('p', { className: 'when' }, el('span', { className: 'dim' }, 'This holds when'), a.conditions.flatMap((c, k) => [k ? el('span', { className: 'dim' }, 'and') : null, inline(c)])) : null,
    GRADES[a.grade] ? el('p', { className: `grade ${a.grade}` }, el('i', { className: `mark ${a.grade}`, ariaHidden: 'true' }), el('span', {}, el('a', { href: `${WEB}credits.html#marks` }, GRADES[a.grade]), a.reason ? ['. ', prose(sentence(a.reason))] : '')) : null];
}
function live(box) {
  const pre = $('.in', box), out = $('.out', box), go = $('.go', box), first = pre.textContent, before = [...out.childNodes], links = $$('a', go), whole = 'whole' in box.dataset;
  const text = el('textarea', { className: 'in', value: first, spellcheck: false, rows: first.split('\n').length });
  text.setAttribute('aria-label', 'Example. Change it and press Enter');
  text.setAttribute('autocapitalize', 'off');
  const run = el('button', { type: 'button', className: 'run' }, 'Run'), hint = 'moves' in box.dataset ? 'Run it, then pull the points.' : '', back = el('button', { type: 'button', hidden: true }, 'As it was'), note = el('span', { className: 'dim' }, hint);
  const fit = () => { text.style.height = 'auto'; text.style.height = `${text.scrollHeight}px`; };
  pre.replaceWith(el('div', { className: 'type' }, text, run));
  go.prepend(back);
  go.append(note);
  // An example inside something folded has no height until it is opened
  new ResizeObserver(() => { if (text.clientWidth !== fit.last) { fit.last = text.clientWidth; fit(); } }).observe(text);
  const changed = () => {
    fit();
    links.forEach(a => { a.href = a.href.replace(/=[^=]*$/, `=${encodeURIComponent(text.value)}`); });
    back.hidden = text.value === first && !box.dataset.ran;
    if (text.value !== first && box.dataset.ran !== text.value) box.dataset.old = ''; else delete box.dataset.old;
  };
  text.addEventListener('input', changed);
  text.addEventListener('focus', () => { if (!DISK) engine.load(() => {}).catch(() => { /* said when it is run */ }); }, { once: true });
  text.addEventListener('keydown', e => {
    if (e.key !== 'Enter' || e.isComposing || e.altKey) return;
    // One line runs with Enter, as a question does, and with Shift+Enter, as a notebook does. Several lines need Enter
    if (e.shiftKey || e.ctrlKey || e.metaKey || !text.value.includes('\n')) { e.preventDefault(); start(); }
  });
  back.onclick = () => { if (busy === box) engine.stop({}); text.value = first; delete box.dataset.ran; out.replaceChildren(...before); changed(); text.focus(); };
  run.onclick = () => { if (busy === box) engine.stop({ crash: 'Stopped.' }); else start(); };
  async function start() {
    const q = text.value.trim();
    if (!q) return;
    if (busy) engine.stop({ crash: 'Stopped.' });
    busy = box;
    const began = performance.now();
    run.textContent = 'Stop';
    run.classList.add('stop');
    out.setAttribute('aria-busy', 'true');
    // Nothing flickers for an answer that is there at once
    const clock = setInterval(() => { const s = (performance.now() - began) / 1000; if (engine.worker && s > 0.4) note.textContent = s < 2 ? 'Working' : `Working, ${Math.floor(s)} s`; if (s > 60 && busy === box) engine.stop({ crash: 'Stopped after a minute. Ask for less at once.' }); }, 200);
    const end = () => { clearInterval(clock); note.textContent = ''; out.removeAttribute('aria-busy'); run.textContent = 'Run'; run.classList.remove('stop'); if (busy === box) busy = null; };
    const fail = m => { out.replaceChildren(el('p', { className: 'no' }, el('b', {}, 'No answer.'), ' ', m)); say(m); };
    try {
      await engine.load((got, all) => { note.textContent = `Loading the engine, this once: ${(got / 1e6).toFixed(1)}${all ? ` of ${(all / 1e6).toFixed(1)}` : ''} MB`; });
    } catch (e) { fail(navigator.onLine ? e.message : 'There is no connection, and the engine was not loaded before.'); end(); return; }
    note.textContent = '';
    if (busy !== box) { end(); return; }
    width = out.clientWidth;
    let some = false;
    const { CARDS, picture, reach, prose, sentence } = kit();
    const place = c => {
      if (!CARDS[c.kind] || c.id === 'features' || LATER.includes(c.kind) || c.id === 'alternatives' || !whole && !PICTURES.includes(c.kind)) return;
      const [, ...body] = CARDS[c.kind](c, '');
      const node = c.kind === 'steps' ? el('details', { className: 'more' }, el('summary', {}, 'Steps'), body) : el('div', { className: 'card' }, whole && !PICTURES.includes(c.kind) ? el('h3', {}, c.title) : null, body);
      out.append(node);
      if (c.kind === 'plot' || c.kind === 'bars') picture(node, c);
      reach(node);
    };
    engine.send({ kind: 'ask', text: q, today: day(), locale: navigator.language || '' }, r => {
      if (r.crash || !(r.out || r.card || r.done)) {
        if (!some && r.crash) fail(r.crash); else if (r.crash) out.append(el('p', { className: 'dim' }, r.crash));
        end();
        return true;
      }
      if (r.out) {
        some = true;
        box.dataset.ran = text.value;
        changed();
        const p = r.out;
        if (p.problem) {
          out.replaceChildren(el('p', { className: 'no' }, el('b', {}, 'Refused.'), ' ', prose(sentence(p.problem.message))));
          if (p.problem.nearest.length) out.append(el('p', { className: 'dim' }, 'These work: ', p.problem.nearest.slice(0, 4).flatMap((l, k) => [k ? ', ' : null, el('a', { href: link(l.query) }, l.text)])));
          say(p.problem.message);
        } else {
          out.replaceChildren(...(p.answer && p.answer.lines.length ? answer(p.answer, p.reading?.area).filter(Boolean) : []));
          p.cards.forEach(place);
          reach(out);
          say(p.answer && p.answer.lines.length ? p.answer.lines.map(l => l.text).join(', ') : 'The picture is drawn.');
        }
        if (r.out.more) return false;
        end();
        return true;
      }
      if (r.card) place(r.card);
      if (r.done) end();
      return !!r.done;
    });
  }
}
if (!DISK) $$('.example:not(.fixed)').forEach(live);

// A part that scrolls sideways must be reachable without a mouse
{
  // What is inside grows by itself when its font arrives, and the box around it does not
  const wide = new ResizeObserver(all => new Set(all.map(e => e.target.closest('.wide[data-name]'))).forEach(w => {
    (w.onscroll = () => w.classList.toggle('over', w.scrollLeft + w.clientWidth < w.scrollWidth - 2))();
    if (w.scrollWidth > w.clientWidth + 1) { w.tabIndex = 0; w.setAttribute('role', 'group'); w.setAttribute('aria-label', w.dataset.name); } else for (const a of ['tabindex', 'role', 'aria-label']) w.removeAttribute(a);
  }));
  $$('.wide[data-name]').forEach(w => [w, ...w.children].forEach(n => wide.observe(n)));
}
// A topic with a question in its address opens that one
function opened() {
  const q = (location.hash.match(/^#q=(.*)/s) || [])[1];
  if (q == null) return;
  let text = '';
  try { text = decodeURIComponent(q); } catch { return; }
  const d = $$('.tap > details').find(d => $('summary span', d).textContent === text);
  if (d) { d.open = true; d.scrollIntoView({ block: 'start' }); $('summary', d).focus({ preventScroll: true }); }
}
/** A place that is folded away, or that is itself a fold, opens when a link leads there. */
function shown() {
  opened();
  let n = null;
  try { n = document.getElementById(decodeURIComponent(location.hash.slice(1))); } catch { return; }
  const folds = [];
  for (let d = n?.closest('details'); d; d = d.parentElement.closest('details')) if (!d.open) folds.push(d);
  if (!folds.length) return;
  folds.forEach(d => { d.open = true; });
  n.scrollIntoView({ block: 'start' });
}
addEventListener('hashchange', shown);
shown();

// The parts of a page stand open beside it where there is room; elsewhere they are one line, and folded again after a choice
{
  const list = $('.here details'), wide = matchMedia('(min-width: 1100px)');
  if (list) {
    const set = () => { list.open = wide.matches; };
    set();
    wide.addEventListener('change', set);
    list.addEventListener('click', e => {
      if (wide.matches) { if (e.target.closest('summary')) e.preventDefault(); } else if (e.target.closest('a')) list.open = false;
    });
    // The part that is being read
    const links = new Map($$('a', list).map(a => [document.getElementById(a.hash.slice(1)), a]));
    let due = false;
    const mark = () => {
      due = false;
      const parts = [...links.keys()], end = innerHeight + scrollY >= document.documentElement.scrollHeight - 2;
      const now = end ? parts.at(-1) : parts.filter(n => n.getBoundingClientRect().top < 160).at(-1);
      links.forEach((a, n) => { if (n === now) a.setAttribute('aria-current', 'true'); else a.removeAttribute('aria-current'); });
    };
    addEventListener('scroll', () => { if (!due) { due = true; requestAnimationFrame(mark); } }, { passive: true });
    if (scrollY) mark();
  }
}

// ---------- the search ----------
const COMMON = new Set('a an the of is in to and or for with from by on at as it what how do does i if my are be that this which whats me you can function functions documentation help'.split(' '));
const KINDS = { f: 'function', p: 'not yet', g: 'guide', t: 'tutorial', x: 'examples', r: 'rule', q: 'example' };
const plain = t => t.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '').replace(/colour/g, 'color').replace(/metre/g, 'meter').replace(/maths\b/g, 'math');
const stem = w => w.length > 4 && w.endsWith('ies') ? `${w.slice(0, -3)}y` : w.length > 4 && /(ss|sh|ch|x)es$/.test(w) ? w.slice(0, -2) : w.length > 3 && w.endsWith('s') && !w.endsWith('ss') ? w.slice(0, -1) : w;
const split = t => plain(t).split(/[^\p{L}\p{N}$]+/u).filter(Boolean).map(stem);
/** The words of a name: StandardDeviation is standard deviation. */
const parts = t => split(t.replace(/([a-z\d])([A-Z])/g, '$1 $2').replace(/([A-Z])([A-Z][a-z])/g, '$1 $2'));
/** Letters that are wrong, missing or too many, as long as there are not more than `most`. */
function slips(a, b, most) {
  if (Math.abs(a.length - b.length) > most) return most + 1;
  let older = [], old = Array.from({ length: b.length + 1 }, (_, k) => k);
  for (let i = 1; i <= a.length; i++) {
    const row = [i];
    for (let j = 1; j <= b.length; j++) {
      row[j] = Math.min(old[j] + 1, row[j - 1] + 1, old[j - 1] + (a[i - 1] !== b[j - 1]));
      if (i > 1 && j > 1 && a[i - 1] === b[j - 2] && a[i - 2] === b[j - 1]) row[j] = Math.min(row[j], older[j - 2] + 1);
    }
    [older, old] = [old, row];
  }
  return old[b.length];
}
let index = null, coming = null;
const entries = () => coming ??= new Promise((ok, no) => document.head.append(el('script', { src: `${DOCS}search.js`, onload: ok, onerror: no }))).then(() => {
  index = self.QuodIndex.map(([kind, title, to, says, words]) => ({ kind, title, to, says, whole: plain(title), name: 'fp'.includes(kind) ? parts(title) : split(title), words: split(words), rest: split(says) }));
});
/** How well one word of the question fits an entry; 0 is not at all. */
function fits(w, e, loose) {
  let best = 0;
  const each = (list, same, begin) => { for (const x of list) { if (x === w) best = Math.max(best, same); else if (w.length > 1 && x.startsWith(w)) best = Math.max(best, begin); } };
  each(e.name, 12, 8);
  if (best < 12) each(e.words, 9, 5);
  if (!best) each(e.rest, 4, 2);
  // One slip is likelier than two: Fatorial is Factorial before it is a tutorial
  const most = w.length > 6 ? 2 : 1;
  if (!best && loose && w.length > 3) for (const x of [...e.name, ...e.words]) if (x.length > 3) { const n = slips(w, x, most); if (n <= most) best = Math.max(best, n < 2 ? 4 : 1); }
  return best;
}
/** With `loose`, words with slips in them are looked for where too few fit as they stand. That takes longer. */
function find(text, loose = true) {
  const whole = plain(text.trim()).replace(/\[.*$/, ''), all = split(text), some = all.filter(w => !COMMON.has(w)), words = some.length ? some : all;
  if (!whole) return [];
  const look = loose => index.map(e => {
    let s = 0, hit = 0;
    for (const w of words) { const f = fits(w, e, loose); s += f; hit += f > 0; }
    // One word of several may be missing, not more
    if (hit < words.length - (words.length > 2)) s = 0;
    s = s / words.length - (words.length - hit) * 3;
    const name = 'fp'.includes(e.kind);
    if (e.whole === whole || name && e.whole.replace('$', '') === whole.replace(/[\s$]/g, '')) s += 40;
    else if (name && whole.length > 1 && e.whole.startsWith(whole.replace(/\s/g, ''))) s += 12 - Math.min(8, e.whole.length - whole.length) / 2;
    if (s <= 0) return null;
    // An example that asks just this
    if (e.kind === 'q' && words.length > 1 && split(e.title).filter(w => !COMMON.has(w)).slice(0, words.length).join() === words.join()) s += 5;
    // Of two that fit alike the one that says less besides; what cannot be computed comes behind
    return [s - Math.min(3, Math.max(0, e.name.length - words.length) * 0.6) - (e.kind === 'p' ? 4 : 0) + ('gtx'.includes(e.kind) ? 1.5 : 0) - (e.kind === 'q' && words.length < 2 ? 2 : 0), e];
  }).filter(Boolean);
  let v = look(false);
  if (v.length < 3 && loose) v = look(true);
  v.sort((a, b) => b[0] - a[0] || a[1].title.length - b[1].title.length);
  // Not ten questions of one kind
  let asked = 0;
  return v.map(x => x[1]).filter(e => e.kind !== 'q' || ++asked < 5).slice(0, 9);
}
{
  const home = $('main.home'), bar = $('.bar');
  const icon = d => { const t = document.createElement('template'); t.innerHTML = `<svg viewBox="0 0 20 20" aria-hidden="true"><path d="${d}"/></svg>`; return t.content.firstChild; };
  const button = (id, name, d) => { const b = el('button', { type: 'button', id, title: name }, icon(d)); b.setAttribute('aria-label', name); return b; };
  const LENS = 'M8.8 14a5.2 5.2 0 1 0 0-10.4a5.2 5.2 0 0 0 0 10.4M12.6 12.6l4 4';
  const input = el('input', { type: 'search', id: 'find-q', autocomplete: 'off', spellcheck: false, placeholder: home ? 'Search: triangle, Plot' : 'Search' });
  input.setAttribute('autocapitalize', 'off');
  input.setAttribute('enterkeyhint', 'go');
  const list = el('ul', { id: 'found', hidden: true }), clear = button('find-clear', 'Clear the search', 'M5 5l10 10M15 5L5 15'), key = el('kbd', {}, '/');
  clear.hidden = true;
  key.setAttribute('aria-hidden', 'true');
  const form = el('form', { id: 'find' }, el('label', { htmlFor: 'find-q', className: 'sr' }, 'Search the documentation'), el('div', { className: 'box' }, input, el('div', { className: 'keys' }, key, clear, home ? el('button', { type: 'submit', id: 'find-go' }, icon(LENS), el('span', {}, 'Search')) : null)), list);
  form.setAttribute('role', 'search');
  list.setAttribute('role', 'listbox');
  list.setAttribute('aria-label', 'Found');
  for (const [k, v] of [['role', 'combobox'], ['aria-expanded', 'false'], ['aria-controls', 'found'], ['aria-autocomplete', 'list'], ['aria-keyshortcuts', '/']]) input.setAttribute(k, v);
  // On a small screen the search of an inner page waits behind its sign, so that the page itself is seen first
  const seek = home ? null : button('seek', 'Search the documentation', LENS);
  const reveal = on => { bar.classList.toggle('finding', on); seek?.setAttribute('aria-expanded', on); };
  if (home) $('h1', home).after(form); else { bar.append(seek, form); seek.setAttribute('aria-controls', 'find'); reveal(false); }
  if (seek) seek.onclick = () => { const on = !bar.classList.contains('finding'); reveal(on); if (on) input.focus(); };
  clear.onclick = () => { input.value = ''; show(); input.focus(); };
  let at = -1;
  const pick = k => {
    const rows = $$('[role=option]', list);
    at = rows.length ? (k + rows.length) % rows.length : -1;
    rows.forEach((r, i) => r.setAttribute('aria-selected', i === at));
    if (at >= 0) { input.setAttribute('aria-activedescendant', rows[at].id); rows[at].scrollIntoView({ block: 'nearest' }); } else input.removeAttribute('aria-activedescendant');
  };
  const close = () => { clearTimeout(slow); list.hidden = true; input.setAttribute('aria-expanded', 'false'); input.removeAttribute('aria-activedescendant'); at = -1; };
  let slow = 0;
  const show = async loose => {
    clearTimeout(slow);
    const text = input.value.trim();
    clear.hidden = !input.value;
    if (!text) { close(); return; }
    try { await entries(); } catch { return; }
    if (input.value.trim() !== text) return;
    const row = (href, title, says, kind) => { const li = el('li', { id: `found-${list.children.length}` }, el('a', { href, tabIndex: -1 }, el('b', {}, title), kind ? el('i', {}, kind) : null, el('span', {}, says))); li.setAttribute('role', 'option'); li.setAttribute('aria-selected', 'false'); list.append(li); };
    list.replaceChildren();
    const v = find(text, loose === true);
    if (v.length < 3 && loose !== true) slow = setTimeout(show, 160, true);
    v.forEach(e => row(DOCS + e.to, e.title, e.says, KINDS[e.kind]));
    row(link(text), `Ask: ${text}`, v.length ? 'Let the program work it out' : 'Nothing here has these words. The program may still know the answer', '');
    list.hidden = false;
    input.setAttribute('aria-expanded', 'true');
    list.style.maxHeight = `${Math.min(560, Math.max(160, innerHeight - list.getBoundingClientRect().top - 16))}px`;
    pick(0);
    say(`${v.length} found`);
  };
  input.addEventListener('focus', () => { entries().catch(() => { coming = null; }); if (input.value) show(); });
  input.addEventListener('input', () => show());
  if (home) (self.requestIdleCallback || setTimeout)(() => entries().catch(() => { coming = null; }));
  input.addEventListener('keydown', e => {
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { e.preventDefault(); if (list.hidden) show(); else pick(at + (e.key === 'ArrowDown' ? 1 : -1)); }
    if (e.key === 'Escape') { if (!list.hidden) { e.preventDefault(); close(); } else if (seek && !input.value && bar.classList.contains('finding')) { reveal(false); seek.focus(); } }
  });
  form.addEventListener('submit', async e => { e.preventDefault(); if (list.hidden || $$('[role=option]', list).length < 4) await show(true); const a = $('[aria-selected=true] a', list); if (a) { close(); a.click(); } });
  addEventListener('pointerdown', e => { if (!form.contains(e.target)) close(); });
  form.addEventListener('focusout', e => { if (!form.contains(e.relatedTarget)) setTimeout(() => { if (!form.contains(document.activeElement)) close(); }, 150); });
  addEventListener('keydown', e => { if (e.key === '/' && !e.ctrlKey && !e.metaKey && !e.altKey && !e.target.closest('input, textarea, select')) { e.preventDefault(); if (seek) reveal(true); input.focus(); input.select(); } });
  self.QuodFind = text => entries().then(() => find(text).map(e => e.title)); // for scripts/check-web.js
}

// ---------- colours ----------
{
  const own = () => { try { return localStorage.getItem('quod.theme') || ''; } catch { return ''; } };
  const pick = el('select', {}, [['', 'As the system'], ['light', 'Light'], ['dark', 'Dark']].map(([value, t]) => el('option', { value }, t)));
  pick.value = own();
  pick.onchange = () => { try { localStorage.setItem('quod.theme', pick.value); } catch { /* storage is off */ } dispatchEvent(new Event('quod-theme')); };
  $('footer p:last-child').append(el('label', {}, 'Colours ', pick));
}
document.documentElement.dataset.ready = 'yes';
// On paper every example is open
addEventListener('beforeprint', () => $$('.sheet details:not(.here *), .guide details:not(.here *)').forEach(d => { d.open = true; }));
}
