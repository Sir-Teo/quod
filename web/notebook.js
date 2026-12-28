'use strict';
// The notebook page. All decisions about the document (what depends on what, what is out of
// date, undo, files) are made by the core in notebook.wasm; the engine in core.wasm and rest.wasm runs in
// a worker so that it can be stopped. This file draws and listens.
const $ = s => document.querySelector(s);
const el = (tag, props = {}, ...kids) => {
  const { data, ...p } = props;
  const n = Object.assign(document.createElement(tag), p);
  if (data) Object.assign(n.dataset, data);
  n.append(...kids.filter(k => k != null && k !== false));
  return n;
};
// Mathematics comes from our own typesetter, which escapes every name and string it prints.
const math = (ml, cls) => { const n = el('span', { className: cls || 'm' }); n.innerHTML = ml; return n; };
const show = (e, cls) => e.mathml ? math(e.mathml, cls) : el('code', { className: cls || '', textContent: e.text });
const enc = new TextEncoder(), dec = new TextDecoder();
const APP = document.currentScript.textContent;
const MAC = /Mac|iPhone|iPad/.test(navigator.platform);
const MOD = MAC ? '⌘' : 'Ctrl+';
const TOUCH = matchMedia('(hover: none)').matches;
const keep = {
  get(k) { try { return localStorage.getItem(k); } catch { return null; } },
  set(k, v) { try { localStorage.setItem(k, v); return true; } catch { return false; } },
  drop(k) { try { localStorage.removeItem(k); } catch { /* storage is off */ } },
};

// ---------- the parts of a single-file page ----------
const part = id => document.getElementById(id);
const ALONE = !!part('quod-core');
const unhide = t => t.replace(/&lt;/g, '<').replace(/&amp;/g, '&');
function unbase64(t) {
  const s = atob(t.trim()), b = new Uint8Array(s.length);
  for (let i = 0; i < b.length; i++) b[i] = s.charCodeAt(i);
  return b;
}
// RFC 1951, the counterpart of pack.rs
function inflate(src) {
  let out = new Uint8Array(src.length * 5), n = 0, at = 0, hold = 0, have = 0;
  const bits = k => {
    while (have < k) { if (at >= src.length) throw new Error('The page is incomplete'); hold |= src[at++] << have; have += 8; }
    const v = hold & (1 << k) - 1;
    hold >>>= k; have -= k;
    return v;
  };
  const room = k => { if (n + k > out.length) { const b = new Uint8Array(Math.max(out.length * 2, n + k)); b.set(out); out = b; } };
  const table = ls => {
    const count = new Uint16Array(16), next = new Uint16Array(16), sym = new Uint16Array(ls.length);
    for (const l of ls) count[l]++;
    count[0] = 0;
    for (let l = 1; l < 16; l++) next[l] = next[l - 1] + count[l - 1];
    ls.forEach((l, s) => { if (l) sym[next[l]++] = s; });
    return { count, sym };
  };
  const read = t => {
    let code = 0, first = 0, k = 0;
    for (let l = 1; l < 16; l++) {
      code |= bits(1);
      const c = t.count[l];
      if (code - first < c) return t.sym[k + code - first];
      k += c; first = first + c << 1; code <<= 1;
    }
    throw new Error('The page is damaged');
  };
  const LEN = [], DIST = [];
  for (let k = 0, b = 3; k < 28; k++) { const e = k < 8 ? 0 : (k >> 2) - 1; LEN.push([b, e]); b += 1 << e; }
  LEN.push([258, 0]);
  for (let k = 0, b = 1; k < 30; k++) { const e = k < 4 ? 0 : (k >> 1) - 1; DIST.push([b, e]); b += 1 << e; }
  for (let last = 0; !last;) {
    last = bits(1);
    const kind = bits(2);
    if (kind === 0) {
      hold = have = 0;
      const k = src[at] | src[at + 1] << 8;
      at += 4;
      room(k); out.set(src.subarray(at, at + k), n); n += k; at += k;
      continue;
    }
    let ll, dd;
    if (kind === 1) {
      ll = table(Array.from({ length: 288 }, (_, k) => k < 144 ? 8 : k < 256 ? 9 : k < 280 ? 7 : 8));
      dd = table(new Array(30).fill(5));
    } else {
      const a = bits(5) + 257, b = bits(5) + 1, c = bits(4) + 4, ls = new Array(19).fill(0);
      for (let k = 0; k < c; k++) ls[[16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15][k]] = bits(3);
      const t = table(ls), v = [];
      while (v.length < a + b) {
        const s = read(t);
        if (s < 16) v.push(s);
        else { const x = s === 16 ? v[v.length - 1] : 0; for (let r = s === 16 ? 3 + bits(2) : s === 17 ? 3 + bits(3) : 11 + bits(7); r--;) v.push(x); }
      }
      ll = table(v.slice(0, a)); dd = table(v.slice(a));
    }
    for (;;) {
      const s = read(ll);
      if (s === 256) break;
      if (s < 256) { room(1); out[n++] = s; continue; }
      const [lb, le] = LEN[s - 257], k = lb + bits(le), [db, de] = DIST[read(dd)], d = db + bits(de);
      room(k);
      for (let j = 0; j < k; j++, n++) out[n] = out[n - d];
    }
  }
  return out.subarray(0, n);
}
/** The modules, and where a saved page has them. */
const MODULES = { 'notebook.wasm': 'quod-core', 'core.wasm': 'quod-engine', 'rest.wasm': 'quod-rest' };
const load = async (name, tell) => ALONE ? inflate(unbase64(part(MODULES[name]).textContent)) : new Uint8Array(await (await QuodCards.fetched(name, tell)).arrayBuffer());

// ---------- the core ----------
let nb;
function send(bytes, f) {
  const p = nb.nb_input(bytes.length);
  new Uint8Array(nb.memory.buffer, p, bytes.length).set(bytes);
  const r = nb[f](), n = new DataView(nb.memory.buffer).getUint32(r, true);
  return dec.decode(new Uint8Array(nb.memory.buffer, r + 4, n));
}
// Most commands answer with the cells that changed; they are kept until the next drawing.
const news = new Map();
/** What was typed and the core has not heard yet. A long notebook takes the core longer than a key may take, so it hears of a
    text once the keys rest, and before anything else that depends on the document. */
let unheard = null, resting = 0;
const TEXT_ONLY = ['look', 'complete', 'boxes', 'builtins'];
function hear() {
  if (!unheard) return;
  const u = unheard;
  unheard = null;
  clearTimeout(resting);
  edit({ op: 'source', id: u.id, text: u.text });
  if (u.word) seal();
}
function write(c, text, word) {
  if (unheard && unheard.id !== c.data.id) hear();
  unheard = { id: c.data.id, text, word: word || !!unheard?.word };
  c.data.source = text;
  paint(c);
  store();
  clearTimeout(resting);
  resting = setTimeout(hear, 220);
}
function core(cmd) {
  if (unheard && !TEXT_ONLY.includes(cmd.do)) hear();
  const r = JSON.parse(send(enc.encode(JSON.stringify(cmd)), 'nb_call'));
  if (r.order) for (const c of r.cells) news.set(c.id, c);
  return r;
}

// ---------- the engine ----------
// The engine is in two halves; how they are put together is said in worker.js.
const WORKER = `let w, core, rest, line = Promise.resolve();
function join() {
  const from = Object.entries(w).find(e => e[0].startsWith('quod-'))[1].value, all = { ...w };
  for (let k = from; k < w.table.length; k++) all[(k - from).toString(16)] = w.table.get(k);
  // Halves of two engines do not fit
  try { new WebAssembly.Instance(rest, { core: all }); } catch { throw new Error('Quod was renewed on the server since this page was opened. Reload the page.'); }
}
// Until the second half is here, what changed the engine is kept. A request that comes to a function of the second half breaks
// off in the middle and leaves the engine unusable: then it begins anew with both halves, hears the same again, and goes on
let heard = [], waiting = null;
async function fresh() {
  w = (await WebAssembly.instantiate(core, { env: { quod_now: () => performance.now() / 1000, quod_pack: pack } })).exports;
  if (rest) join();
}
// Tables that few questions need, by name: those that came with the page, and those that were fetched
let packs = new Map(), beside;
const input = b => { const p = w.quod_input(b.length); new Uint8Array(w.memory.buffer, p, b.length).set(b); };
function pack(at, n) {
  const name = dec.decode(new Uint8Array(w.memory.buffer, at, n));
  if (!packs.has(name)) {
    if (!beside) throw new Error('This needs a table that was not used before the notebook was saved as one page. Open it in Quod on the web once, and save it again');
    const r = new XMLHttpRequest();
    r.open('GET', beside + name + '.pack', false);
    r.responseType = 'arraybuffer';
    try { r.send(); } catch { /* no connection */ }
    if (r.status !== 200) throw new Error('This needs a table that is not on this device yet. Run it again when there is a connection');
    packs.set(name, new Uint8Array(r.response));
    postMessage({ pack: name, bytes: packs.get(name) });
  }
  input(packs.get(name));
}
const enc = new TextEncoder(), dec = new TextDecoder();
function call(f, t, arg) {
  input(enc.encode(t));
  const r = w[f](arg), n = new DataView(w.memory.buffer).getUint32(r, true);
  return JSON.parse(dec.decode(new Uint8Array(w.memory.buffer, r + 4, n)));
}
/** One request, and what it gives. */
function act(data) {
  if (data.lend) { const n = enc.encode(data.lend + '\\n'), b = new Uint8Array(n.length + data.bytes.length); b.set(n); b.set(data.bytes, n.length); input(b); w.quod_lend(); return null; }
  if (data.reset) { w.quod_reset(); return null; }
  const [f, t] = data.records ? ['quod_stale', data.records] : data.pull ? ['quod_pull', data.pull] : data.turn ? ['quod_turn', data.turn] : data.plot ? ['quod_plot', data.plot] : data.names ? ['quod_names', ''] : data.value ? ['quod_value', data.value] : ['quod_answer', data.who + '\\n' + data.text];
  return call(f, t, data.svg ? 1 : 0);
}
function answer(data) {
  // A file that is lent while a cell waits is read by the engine that comes, and must not take the place of the cell
  if (waiting && data.lend) { heard.push(data); return; }
  try {
    const out = act(data);
    if (!rest) { if (data.reset) heard = heard.filter(d => d.lend); if (data.lend || data.text != null || data.turn) heard.push(data); }
    if (!data.lend) postMessage({ id: data.id, out });
  } catch (e) {
    // A table that cannot be had is an error like others; what WebAssembly itself breaks off may lack the second half
    if (!rest && !(e instanceof Error && e.constructor === Error)) { waiting = data; postMessage({ id: data.id, wait: true }); }
    else postMessage({ id: data.id, crash: String(e && e.message || e) });
  }
}
onmessage = ({ data }) => { line = line.then(async () => {
  if (data.wasm) { ({ packs, beside } = data); [core, rest] = await Promise.all([data.wasm, data.rest].map(b => b && WebAssembly.compile(b))); await fresh(); return; }
  if (data.rest) {
    rest = await WebAssembly.compile(data.rest);
    if (waiting) { await fresh(); for (const d of heard) act(d); } else join();
    heard = [];
    if (waiting) { const d = waiting; waiting = null; postMessage({ id: d.id, again: true }); answer(d); }
    return;
  }
  answer(data);
}).catch(e => { setTimeout(() => { throw e; }); }); };`;
const engine = {
  core: null, wasm: null, rest: null, // the bytes of the modules, for new workers and saved pages
  packs: new Map(), // the tables that were needed so far, for the same
  files: new Map(), // what calculations may read
  worker: null, seq: 0, open: null, up: null,
  /** The first half does what most cells need. The second comes behind it, and a cell that needs it waits. */
  start() {
    if (!this.up) loading('the engine');
    return this.up ??= load('core.wasm', far => loading('the engine', far)).then(wasm => { this.wasm = wasm; this.boot(); this.whole().catch(() => {}); }, e => { this.up = null; throw e; }).finally(() => loading(''));
  },
  coming: null,
  whole() {
    return this.coming ??= load('rest.wasm', far => { if (this.open?.waits) loading('the rest of the engine', far); }).then(rest => { this.rest = rest; this.worker.postMessage({ rest }); }, e => {
      this.coming = null;
      if (this.open?.waits) { loading(''); this.stop(`This needs the second half of the engine, and it could not be loaded. ${e.message}`); }
      throw e;
    });
  },
  boot() {
    const url = URL.createObjectURL(new Blob([WORKER], { type: 'text/javascript' }));
    const w = this.worker = new Worker(url);
    w.onmessage = ({ data }) => { if (w !== this.worker) return; if (data.pack) { this.packs.set(data.pack, data.bytes); return; } const f = this.open; if (f && f.id === data.id) {
      if (data.wait) { clearTimeout(f.timer); f.waits = true; loading('the rest of the engine', ''); draw(); this.whole().catch(() => {}); return; }
      if (data.again) { f.waits = false; loading(''); f.arm(); return; }
      this.open = null; clearTimeout(f.timer); f.done(data);
    } };
    w.onerror = e => this.fail(e.message || 'The engine could not start.');
    w.postMessage({ wasm: this.wasm, rest: this.rest, packs: this.packs, beside: ALONE ? '' : new URL('packs/', location.href).href });
    for (const [lend, bytes] of this.files) w.postMessage({ lend, bytes });
    setTimeout(() => URL.revokeObjectURL(url), 5000);
  },
  /** One request after the other. A picture that is dragged asks as well. */
  async ask(msg) {
    try { await this.start(); } catch (e) { return { why: `The engine could not be loaded. ${e.message}` }; }
    // These two look at every function there is
    if (msg.names || msg.records) try { await this.whole(); } catch { return {}; }
    if (this.cut != null) { const why = this.cut; this.cut = null; return { why }; }
    while (this.open) await this.open.over;
    const over = new Promise(done => {
      const id = ++this.seq, s = limit();
      const f = this.open = { id, done, arm() { f.timer = setTimeout(() => engine.stop(`Stopped after ${s} seconds.`), s * 1000 + 5000); } };
      f.arm();
      this.worker.postMessage({ id, ...msg });
    });
    this.open.over = over;
    return over;
  },
  cut: null, // why it was stopped before it was there
  stop(why) { if (!this.worker) { if (pumping) this.cut = why; return; } this.worker.terminate(); if (this.open?.waits) loading(''); this.boot(); this.fail(why); },
  fail(why) { const f = this.open; this.open = null; if (f) { clearTimeout(f.timer); f.done({ why }); } },
};
/** Which answers from the file were made with a function that has changed since? */
async function aged() {
  const old = [...cells.values()].flatMap(c => c.data.answers.filter(a => !a.live && a.record).map(a => [c, a]));
  if (!old.length || pumping || engine.open) return;
  const { out } = await engine.ask({ records: old.map(([, a]) => a.record).join('\n') });
  if (out) old.forEach(([c, a], k) => { if (out[k]) { a.aged = true; if (c.node) drawAnswers(c); } });
}
/** The date, the language, no time, and how long it may take, for questions such as "days until Christmas". */
const who = () => { const d = new Date(), two = n => String(n).padStart(2, '0'); return `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())} ${navigator.language || ''} - ${limit()}`; };
/** The seconds that a cell may take. The engine stops by itself then and keeps what was defined; only if it does not, the worker is ended. */
const limit = () => Number(keep.get('quod.limit')) || 20, LONG = 300;

// ---------- running ----------
let pumping = false, tell = null;
let halted = false; // somebody stopped it, and cells may be left
const slides = new Map(); // positions of inputs being dragged, waiting for the engine
async function pump() {
  if (pumping) return;
  pumping = true;
  let due = 0;
  for (;;) {
    for (const [k, v] of slides) {
      slides.delete(k);
      const s = core({ do: 'slide', id: v.id, name: v.name, value: v.value });
      if (s.error) complain(v.id, s.error);
      else core({ do: 'run', ids: [v.id], follow: true });
    }
    const a = core({ do: 'next' });
    if (a.done) break;
    const t = performance.now();
    if (t > due) { draw(); due = performance.now() + Math.max(60, 4 * (performance.now() - t)); } // a long notebook costs more to draw
    const r = await engine.ask(a.reset ? { reset: true } : { text: a.ask, who: who() });
    if (r.why || r.crash) {
      if (r.crash) engine.stop('');
      core({ do: 'lost', reason: r.why || 'The engine ran out of room on this one and was restarted.' });
    } else core({ do: 'reply', answer: r.out });
  }
  pumping = false;
  draw();
  store();
  if (tell) {
    const c = cells.get(tell), a = c && c.data.answers[c.data.answers.length - 1];
    if (a) say(a.error || a.words || a.result && `${a.result.text}. ${a.grade !== 'none' ? GRADES[a.grade][0] : ''}` || 'Done');
    tell = null;
  }
}
const say = t => { $('#say').textContent = t; };
/** The cells say at once that they run; the core and the engine begin after the picture of that. */
function start(ids, go) {
  halted = false;
  const on = ids.map(id => cells.get(id)).filter(c => c?.node && runs(c.data));
  on.forEach((c, k) => { c.node.classList.remove('stale'); c.node.classList.add(k ? 'queued' : 'running'); });
  let gone = false;
  const f = () => { if (gone) return; gone = true; seal(); go(); on.forEach(c => { if (cells.get(c.data.id) === c) patch(c); }); pump(); };
  requestAnimationFrame(() => setTimeout(f, 0));
  setTimeout(f, 60); // a page in the background has no pictures
}
function run(ids, follow = true) { if (passing) banner(''); start(ids, () => { core({ do: 'run', ids, follow }); tell = ids[ids.length - 1]; }); }
function runAll(force) {
  const ids = force && S.mode === 'reactive' ? S.order.filter(id => runs(cells.get(id).data)) : null;
  start(ids || [], () => core(ids ? { do: 'run', ids, follow: true } : { do: 'runall' }));
}
const runs = c => ['code', 'ask', 'slider'].includes(c.kind);

// ---------- editing ----------
let S = { order: [], cells: [] }, sealing = 0;
const cells = new Map(); // id → { data, node, ... }
const seal = () => { clearTimeout(sealing); core({ do: 'seal' }); };
function edit(e) {
  const s = core({ do: 'edit', edit: e });
  if (s.error) { say(s.error); return []; }
  draw(s);
  store();
  clearTimeout(sealing);
  sealing = setTimeout(seal, 1200);
  return s.made;
}
const index = id => S.order.indexOf(id);
function insert(at, kind, text = '', level, attrs) {
  seal();
  const [id] = edit({ op: 'insert', at, kind, level, text });
  if (attrs) for (const k in attrs) edit({ op: 'attr', id, name: k, value: attrs[k] });
  seal();
  focusCell(id);
  return id;
}
function remove(ids) {
  const at = Math.min(...ids.map(index));
  seal();
  edit({ op: 'remove', ids });
  seal();
  focusGap(at);
  settle();
}
// Results that lost or regained a definition are brought up to date, if that is wanted.
function settle() { if (S.mode === 'reactive' && S.order.some(id => cells.get(id).data.status === 'stale')) { core({ do: 'run', ids: [], follow: true }); pump(); } }
function rewind(what) {
  const old = new Map([...cells].map(([id, c]) => [id, c.data.source]));
  seal();
  draw(core({ do: what }));
  store();
  const c = S.order.map(id => cells.get(id)).find(c => old.get(c.data.id) !== c.data.source);
  if (c) {
    // The caret goes where the text changed
    const a = old.get(c.data.id) || '', b = c.data.source;
    let k = 0;
    while (k < Math.min(a.length, b.length) && a[a.length - 1 - k] === b[b.length - 1 - k]) k++;
    focusCell(c.data.id, b.length - k);
  }
  settle();
}

// ---------- drawing ----------
const GRADES = {
  proved: ['Proved', 'An independent checker proved it'],
  exact: ['Exact', 'Worked out by rules that always hold'],
  certified: ['Certified', 'Rigorous bounds guarantee it'],
  sourced: ['Sourced', 'It follows from the source named with it'],
  checked: ['Checked', 'A test with numbers agrees, or machine numbers were used'],
  unverified: ['Unverified', 'One method gave it and nothing confirms it'],
};
const mark = g => el('span', { className: `mark ${g}`, title: (GRADES[g] || [''])[0], ariaHidden: 'true' });
const doc = $('#doc');
function draw(s = core({ do: 'state' })) {
  S = { ...S, ...s };
  const on = new Set(S.order), changed = [...news.values()].filter(c => on.has(c.id));
  news.clear();
  for (const c of changed) {
    const old = cells.get(c.id);
    if (old) { old.last = old.data; old.data = c; } else cells.set(c.id, { data: c, node: null });
  }
  for (const [id, c] of cells) if (!on.has(id)) { if (c.node) c.node.remove(); cells.delete(id); }
  let next = doc.firstElementChild;
  for (const id of S.order) {
    const c = cells.get(id);
    if (!c.node) make(c);
    if (c.node !== next) doc.insertBefore(c.node, next); else next = next.nextElementSibling;
  }
  for (const c of changed) patch(cells.get(c.id));
  group();
  if (document.activeElement !== $('#title')) $('#title').value = S.title;
  document.body.classList.toggle('bare', bare());
  document.title = `${S.name} · Quod`;
  $('#undo').disabled = !S.undo;
  $('#redo').disabled = !S.redo;
  dock();
}
const GAP = [['Code', 'code'], ['Text', 'text'], ['Heading', 'heading', 2], ['Question', 'ask'], ['Slider', 'slider'], ['Proof', 'proof']];
function gap(at) {
  const g = el('div', { className: 'gap', tabIndex: -1, ariaLabel: 'Between two cells. Type to add a code cell, or choose a kind.' });
  g.setAttribute('role', 'group');
  g.dress = () => {
    if (g.firstChild) return;
    const plus = el('button', { type: 'button', className: 'plus', title: 'Add a cell here', ariaLabel: 'Add a cell here', onclick: e => { mark1(g, true); (e.detail ? g : plus.nextSibling).focus({ preventScroll: true }); } });
    plus.append(icon('plus'));
    g.append(plus, ...GAP.map(([t, k, l]) => el('button', { type: 'button', textContent: t, onclick: () => addCell(at(), k, l) })));
  };
  g.addEventListener('focus', () => { mark1(g, true); });
  g.addEventListener('focusout', e => { if (!g.contains(e.relatedTarget)) mark1(g, false); });
  g.addEventListener('keydown', e => gapKey(e, at()));
  g.addEventListener('paste', e => { e.preventDefault(); paste(e, at()); });
  g.addEventListener('mousedown', e => { if (e.target === g) { e.preventDefault(); g.focus({ preventScroll: true }); } });
  return g;
}
const STARTS = { slider: 'a = 1 from 0 to 10 step 1', proof: 'Prove: ' };
// A proof is a question with more than one line: the statement, and the lines that show it
const isProof = d => d.kind === 'ask' && d.attrs.look === 'proof';
const addCell = (at, k, l) => k === 'proof' ? insert(at, 'ask', STARTS.proof, undefined, { look: 'proof' }) : insert(at, k, STARTS[k] || '', l);
function toProof(id) {
  const t = cells.get(id).data.source.trim();
  convert(id, 'ask', undefined, t || STARTS.proof);
  edit({ op: 'attr', id, name: 'look', value: 'proof' });
  focusCell(id, 'end');
}
function mark1(g, on) { g.dress(); document.querySelectorAll('.gap.on').forEach(x => x.classList.remove('on')); g.classList.toggle('on', on); }
function make(c) {
  const id = c.data.id;
  c.node = el('section', { className: 'cell', tabIndex: -1, data: { id } });
  c.gap = gap(() => index(id));
  c.body = el('div', { className: 'body' });
  // One bracket for a cell; those of its sections are drawn beside it while it is in use, see rails()
  const take = e => pick([id], e.shiftKey || TOUCH && picked.length > 0);
  c.node.append(c.gap, c.body, el('button', { type: 'button', className: 'br', tabIndex: -1, title: 'Select this cell', ariaLabel: 'Select this cell', onmousedown: e => { e.preventDefault(); take(e); }, onclick: e => { if (!e.detail) take(e); } }));
}
/** The buttons of a cell and of the places around it are made when it is first used or pointed at: a long notebook has
    thousands of them, and one is seen at a time. */
function dress(n) {
  if (n === tail) return;
  const c = cells.get(n.dataset.id), at = n.nextElementSibling;
  if (!c) return;
  c.gap.dress();
  if (at && !at.classList.contains('closed-in')) at.querySelector('.gap').dress();
  if (!c.acts.firstChild) { c.acts.append(...acts(c)); called(c); }
}
/** What can be done with a cell, beside it. */
function acts(c) {
  const id = c.data.id, still = b => { b.addEventListener('pointerdown', e => e.preventDefault()); b.addEventListener('mousedown', e => e.preventDefault()); return b; }; // the caret stays
  const play = runs(c.data) && c.data.kind !== 'slider' && still(el('button', { type: 'button', className: 'icon run', title: 'Run this cell (Shift+Enter)', ariaLabel: 'Run this cell', onclick: () => { if (/running|queued/.test(c.node.className)) stop(); else { go(c); if (TOUCH) document.activeElement.blur(); } } }));
  if (play) play.append(icon('run'), icon('halt'));
  const more = still(el('button', { type: 'button', className: 'icon dots', title: 'More for this cell', ariaLabel: 'More for this cell', onclick: () => cellMenu(more, cells.get(id)) }));
  more.setAttribute('aria-haspopup', 'menu');
  more.append(dots());
  return play ? [play, more] : [more];
}
/** Runs one cell as it is asked for by hand. */
function go(c) {
  popdown();
  // A statement alone would be answered with the machine's own proof
  if (isProof(c.data) && c.area && !c.data.source.includes('\n')) rewrite(c.data.id, `${c.data.source}\n`);
  if (runs(c.data)) run([c.data.id]);
}
const dots = () => el('i', { className: 'more', ariaHidden: 'true' });
const cls = c => `cell ${c.kind === 'code' || c.kind === 'ask' || c.kind === 'slider' || c.kind === 'heading' ? c.kind : 'text'}${c.kind === 'heading' ? ` l${c.level}` : ''} ${c.status}${c.kind === 'code' && !c.answers.length ? ' plain' : ''}`;
function patch(c) {
  const d = c.data, look = d.kind === 'code' && d.attrs.look === 'formula';
  const shape = `${d.kind} ${look || isProof(d)}`;
  if (c.shape !== shape) { c.shape = shape; build(c, look); }
  const keepers = ['sel', 'active', 'closed-in'].filter(k => c.node.classList.contains(k));
  c.node.className = [cls(d), ...keepers].join(' ');
  if (!c.node.classList.contains('active')) c.node.style.containIntrinsicSize = `auto ${tall(d)}px`;
  called(c);
  if (d.kind === 'heading' || !runs(d)) {
    if (c.show.innerHTML !== d.html) c.show.innerHTML = d.html;
    for (const a of c.show.querySelectorAll('a')) { a.target = '_blank'; a.rel = 'noopener noreferrer'; }
  }
  if (c.area && c.area.value !== d.source) { c.area.value = d.source; growAll([c.area]); }
  if (c.fx && c.fx.text !== d.source) c.fx.set(d.source);
  if (runs(d)) {
    if (c.tag) c.tag.textContent = d.label ? `In[${d.label}]` : '';
    paint(c);
    const knobs = d.kind === 'slider' || d.controls.length ? d.controls : [];
    drawKnobs(c, knobs);
    // A mistake that has not been reported as a result yet
    const p = d.problem && !d.answers.length && !typing(c) ? d.problem.text : c.complaint || '';
    if (c.said.textContent !== p) c.said.textContent = p;
    c.said.hidden = !p;
    if (d.kind === 'slider') c.ed.hidden = !(c.open || d.problem);
    const key = JSON.stringify([d.answers, d.label]);
    if (c.key !== key) { c.key = key; drawAnswers(c); }
  }
}
/** The number tells one cell from another for somebody who hears them. */
function called(c) {
  const d = c.data, at = d.label ? `, In ${d.label}` : '';
  for (const n of [c.area, ...c.acts.children]) if (n) n.ariaLabel = `${n.said ??= n.ariaLabel}${at}`;
  if (d.kind === 'heading') { c.show.role = 'heading'; c.show.ariaLevel = String(d.level || 2); }
}
/** About how high a cell will be before it was ever drawn, so that the length of the page is right from the start. */
function tall(d) {
  if (!runs(d)) return d.kind === 'heading' ? 70 : 40 + 25 * Math.ceil(d.source.length / 80);
  const card = x => (x.scene || x.html ? 470 : 60 + 40 * (x.rows || x.steps || x.lines || []).length);
  return 60 + 23 * d.source.split('\n').length + d.answers.reduce((h, a) => h + (a.plot ? 420 : 40) + (a.cards || []).reduce((s, x) => s + card(x), 0), 0);
}
const writing = c => document.activeElement === (c.fx ? c.fx.trap : c.area);
const typing = c => c.node.contains(document.activeElement) && document.activeElement !== c.node;
function complain(id, t) { const c = cells.get(id); if (c) { c.complaint = t; patch(c); } }
function build(c, look) {
  const d = c.data;
  c.body.replaceChildren();
  c.area = c.fx = c.hl = c.tag = null;
  c.acts = el('div', { className: 'acts' });
  c.key = '';
  const area = holder => {
    const names = { code: 'Code', ask: 'Question in words', slider: 'Slider', heading: 'Heading' };
    const a = el('textarea', { rows: 1, spellcheck: !runs(d), autocapitalize: 'off', autocomplete: 'off', placeholder: holder || '', ariaLabel: isProof(d) ? 'Proof, line by line: the statement, then one step on each line' : names[d.kind] || 'Text' });
    a.setAttribute('autocorrect', 'off');
    if (d.kind === 'code') for (const [k, v] of [['aria-autocomplete', 'list'], ['aria-controls', 'complete']]) a.setAttribute(k, v);
    a.addEventListener('input', () => typed(c, a));
    a.addEventListener('keydown', e => areaKey(e, c, a));
    a.addEventListener('focus', () => { later(() => { paint(c); hint(c); }); });
    a.addEventListener('blur', () => { popdown(); hint(c); later(() => { if (cells.has(d.id)) { paint(c); patch(c); } }); });
    a.addEventListener('scroll', () => { a.scrollTop = 0; });
    return a;
  };
  if (!runs(d)) {
    c.show = el('div', { className: 'show', tabIndex: 0, ariaDescription: 'Press Enter to edit', data: { empty: d.kind === 'heading' ? 'Heading' : 'Text' } });
    c.show.addEventListener('click', e => { if (!e.target.closest('a') && getSelection().isCollapsed) focusCell(d.id); });
    c.show.addEventListener('keydown', e => { if (e.key === 'Enter' && e.target === c.show) { e.preventDefault(); e.stopPropagation(); focusCell(d.id); } });
    c.area = area(d.kind === 'heading' ? 'Heading' : 'Text with **bold**, *italics*, lists, links and $formulas$');
    c.ed = el('div', { className: 'ed', hidden: true }, c.area);
    c.area.addEventListener('blur', () => { c.ed.hidden = true; c.show.hidden = false; });
    c.fold = d.kind === 'heading' ? el('button', { className: 'fold', type: 'button', onclick: () => fold(d.id) }) : null;
    c.body.append(c.fold || '', c.show, c.ed, c.acts);
    return;
  }
  c.said = el('p', { className: 'said', hidden: true });
  c.said.setAttribute('role', 'alert');
  c.knobs = el('div', { className: 'knobs', hidden: true });
  c.out = el('div', { className: 'out' });
  c.tag = el('div', { className: 'tag' });
  if (look) {
    c.fx = new Formula(c);
    c.ed = c.fx.node;
  } else {
    c.area = area(isProof(d) ? 'Prove: if n is odd then n^2 is odd' : d.kind === 'ask' ? 'Ask in words, such as: integrate x^2 from 0 to 1' : '');
    c.hl = el('div', { className: 'hl', ariaHidden: 'true' });
    c.ed = el('div', { className: 'ed' }, d.kind === 'code' ? c.hl : '', c.area);
  }
  if (d.kind === 'slider') {
    c.body.append(c.tag, c.knobs, c.ed, c.said, c.acts);
    return;
  }
  c.body.append(el('div', { className: 'part in' }, c.tag, el('div', { className: 'box' }, c.ed, c.acts), c.said), c.knobs, c.out);
}
const later = f => setTimeout(f, 0);
const GROWS = CSS.supports('field-sizing', 'content'); // the browser does it, and only for what is on the screen
function grow(a) { if (GROWS) return; a.style.height = 'auto'; a.style.height = a.scrollHeight + 'px'; }
// Many at once: every measurement after a change lays out the whole page again
let ungrown = new Set();
function growAll(as) {
  if (GROWS) return;
  if (!ungrown.size) queueMicrotask(() => {
    const all = [...ungrown];
    ungrown = new Set();
    for (const a of all) a.style.height = 'auto';
    const h = all.map(a => a.scrollHeight);
    all.forEach((a, k) => { a.style.height = `${h[k]}px`; });
  });
  for (const a of as) ungrown.add(a);
}
addEventListener('resize', () => { growAll([...cells.values()].filter(c => c.area && c.ed && !c.ed.hidden).map(c => c.area)); fit(document.querySelectorAll('.result')); });

// Section brackets, and cells hidden under closed headings
function group() {
  const open = [], spans = [];
  S.order.forEach((id, k) => {
    const d = cells.get(id).data;
    if (d.kind === 'heading') while (open.length && open[open.length - 1].level >= d.level) open.pop();
    if (d.kind === 'heading') { const g = { id, level: d.level, from: k, to: k, shut: d.attrs.closed === 'yes' }; open.push(g); spans.push(g); }
    for (const g of open) g.to = k;
  });
  const key = JSON.stringify([S.order, spans]);
  if (key === group.key) return;
  group.key = key;
  for (const g of spans) g.depth = spans.filter(h => h.from < g.from && h.to >= g.from).length + 1;
  group.spans = spans;
  rails();
  S.order.forEach((id, k) => {
    const c = cells.get(id), mine = spans.filter(g => g.from <= k && k <= g.to);
    c.node.classList.toggle('closed-in', mine.some(g => g.shut && g.from < k));
    const own = mine.find(g => g.from === k);
    if (c.fold) {
      const n = own ? own.to - own.from : 0;
      c.fold.hidden = !n;
      c.fold.classList.toggle('shut', !!own && own.shut);
      c.fold.ariaExpanded = String(!(own && own.shut));
      c.fold.ariaLabel = own && own.shut ? `Show ${n} hidden cell${n > 1 ? 's' : ''}` : 'Fold this section';
      c.fold.dataset.n = own && own.shut ? `${n} hidden` : '';
    }
  });
}
/** The brackets of the sections around the cell in use or under the pointer. */
let over = null, drawing = 0;
function rails(id = over) {
  over = id;
  if (drawing) return;
  drawing = requestAnimationFrame(() => {
    drawing = 0;
    const k = index(over ?? here), box = $('#rails');
    const mine = k < 0 ? [] : (group.spans || []).filter(g => g.from <= k && k <= g.to && g.to > g.from);
    const old = [...box.children];
    mine.forEach((g, j) => {
      const b = old[j] || box.appendChild(el('button', { type: 'button', tabIndex: -1, className: 'grp', title: 'Select this section. Double-click to fold it', ariaLabel: 'Select this section' }));
      b.onmousedown = e => { e.preventDefault(); if (e.detail > 1) fold(g.id); else pick(S.order.slice(g.from, g.to + 1)); };
      b.onclick = e => { if (!e.detail) pick(S.order.slice(g.from, g.to + 1)); };
      const from = cells.get(g.id), last = cells.get(S.order[g.shut ? g.from : g.to]);
      if (!from?.node || !last?.node) return;
      const top = from.node.offsetTop + from.gap.offsetHeight;
      b.style.top = `${top}px`;
      b.style.height = `${last.node.offsetTop + last.node.offsetHeight - top}px`;
      b.style.setProperty('--depth', Math.min(3, mine.length - 1 - j));
      b.classList.toggle('shut', g.shut);
    });
    old.slice(mine.length).forEach(b => b.remove());
  });
}
/** The smallest section around these cells that has more in it than they; at last the whole notebook. */
function wider(ids) {
  const ks = ids.map(index), lo = Math.min(...ks), hi = Math.max(...ks);
  const g = (group.spans || []).filter(g => g.from <= lo && hi <= g.to && g.to - g.from > hi - lo).sort((a, b) => a.to - a.from - b.to + b.from)[0];
  return g ? S.order.slice(g.from, g.to + 1) : [...S.order];
}
function fold(id) { const c = cells.get(id); seal(); edit({ op: 'attr', id, name: 'closed', value: c.data.attrs.closed === 'yes' ? null : 'yes' }); seal(); }
function unfold(id) {
  const k = index(id);
  let level = 9;
  for (let j = k; j >= 0; j--) {
    const d = cells.get(S.order[j]).data;
    if (d.kind !== 'heading' || d.level >= level && j < k) continue;
    if (j < k && d.attrs.closed === 'yes') fold(d.id);
    level = d.level;
  }
}

// ---------- answers ----------
function drawAnswers(c) {
  const d = c.data, headed = x => x.querySelector('summary')?.textContent, open = new Set([...c.out.querySelectorAll('details[open]')].map(headed));
  c.out.replaceChildren(...d.answers.map(a => {
    const p = el('div', { className: 'part' }, el('div', { className: 'tag', textContent: d.label && a.ok && (a.result || a.plot) ? `Out[${d.label}]` : '' }), answer(c, a));
    return p;
  }));
  if (open.size) c.out.querySelectorAll('details').forEach(x => { if (open.has(headed(x))) { x.hidden = false; x.open = true; } });
  fit(c.out.querySelectorAll('.result'));
}
// "Solve [equation] for x": a request in words around its mathematics
const reads = r => [r.verb && el('span', { textContent: r.verb }), r.mathml && math(r.mathml), r.tail && el('span', { textContent: r.tail })].filter(Boolean);
function answer(c, a) {
  const box = el('div', { className: 'ans' });
  if (!a.ok) {
    box.append(el('p', { className: 'error', textContent: a.error }));
    if (a.live && limit() < LONG && /took too long|^Stopped after/.test(a.error)) box.append(el('button', { type: 'button', className: 'tool', textContent: `Allow ${LONG / 60} minutes and run again`, onclick: () => { keep.set('quod.limit', LONG); run([c.data.id]); } }));
    return box;
  }
  const add = n => box.append(n);
  // The result leads. Beside it stands how far it was checked, in one word; the reason opens below
  const lead = el('div', { className: 'lead' });
  let why = null;
  if (a.printed.length) add(el('div', { className: 'printed', textContent: a.printed.join('\n') }));
  if (c.data.kind === 'ask' && a.reading) add(el('div', { className: 'read dim' }, ...reads(a.reading)));
  add(lead);
  if (a.formula) lead.append(el('div', { className: 'result', tabIndex: -1 }, math(a.formula)));
  else if (a.words) lead.append(el('div', { className: 'words' }, ...a.words.split('; ').map(w => el('p', {}, prose(w)))));
  else if (a.result) {
    const r = el('div', { className: 'result', tabIndex: -1 });
    if (a.result.lines && a.result.lines.length) r.append(el('div', { className: 'lines' }, ...a.result.lines.map(l => math(l))));
    else r.append(show(a.result));
    lead.append(r);
  }
  if (a.decimal) {
    // 75/2 is 37.5 and nothing follows: its zeros say nothing
    const ends = a.result && /^-?\d+\/(\d+)$/.exec(a.result.text), short = a.decimal.text.replace(/(\.\d*?)0+$/, '$1');
    let d = ends ? BigInt(ends[1]) : 3n;
    for (const p of [2n, 5n]) while (d % p === 0n) d /= p;
    const all = d === 1n && short.length < 18;
    add(el('p', { className: 'decimal', textContent: (all || a.ends ? '= ' : '≈ ') + (all ? short.replace(/\.$/, '') : a.decimal.text) }));
  }
  if (GRADES[a.grade]) {
    const [n] = GRADES[a.grade];
    // An answer that came with the file is what the file says, not what this engine found
    why = el('p', { className: 'reason', hidden: !a.aged }, a.live ? el('span', {}, because(a.reason)) : `${a.reason ? a.reason.replace(/\.?$/, '. ') : ''}${a.aged ? 'A function that was used has changed since, so run the cell again.' : 'Run the cell to check it here.'}`);
    lead.append(el('button', { type: 'button', className: `grade ${a.live ? a.grade : ''}`, title: 'Why?', ariaExpanded: String(!why.hidden), onclick: e => { why.hidden = !why.hidden; e.currentTarget.ariaExpanded = String(!why.hidden); } }, a.live ? mark(a.grade) : null, el('span', { textContent: a.live ? n : `Saved as ${n.toLowerCase()}` })));
    add(why);
  } else if (!a.live && a.result) add(el('p', { className: 'reason', textContent: 'Saved with the file, not computed here yet' }));
  if (a.conditions.length) add(el('p', { className: 'when' }, el('span', { className: 'dim', textContent: 'Valid when' }), ...a.conditions.map(x => show(x))));
  if (a.notes.length) add(el('ul', { className: 'notes' }, ...a.notes.map(n => el('li', {}, prose(n)))));
  if (a.sources && a.sources.length) add(el('p', { className: 'notes' }, el('span', { className: 'dim', textContent: 'Source' }), ` ${a.sources.join('; ')}`));
  if (a.plot) add(plot(a.plot, Math.min(640, Math.max(280, doc.clientWidth - (innerWidth > 720 ? 130 : 48))), a.plot.curves.length === 2 && NAMES[a.title]));
  // A picture says itself how it was drawn
  if (a.grade === 'none' && a.reason && !(a.cards || []).some(x => x.scene)) add(el('p', { className: 'reason', textContent: a.reason }));
  for (const x of a.cards || []) add(card(c, x));
  if (a.steps.length) add(el('details', { className: 'steps' }, el('summary', { textContent: 'Show the steps' }), el('ol', {}, ...a.steps.map(step))));
  let more = null;
  if (a.related.length) {
    // It waits in the menu beside the result, and is gone again when it is closed
    more = el('details', { hidden: true, ontoggle: () => { if (!more.open) more.hidden = true; } }, el('summary', { textContent: 'More about this' }), el('dl', { className: 'related' }, ...a.related.flatMap(r => [
      el('dt', {}, mark(r.grade), el('button', { type: 'button', textContent: r.title, title: 'Ask this in a new cell', onclick: () => run([insert(index(c.data.id) + 1, 'ask', r.query)]) })),
      el('dd', {}, ...(r.result.lines.length ? r.result.lines.map(l => math(l)) : [r.result.text === '{}' ? 'None' : show(r.result)]), ...(r.conditions.length ? [el('span', { className: 'when' }, el('span', { className: 'dim', textContent: 'when' }), ...r.conditions.map(x => show(x)))] : [])),
    ])));
    add(more);
  }
  const rest = [a.result?.tex && ['Copy as TeX', '', async () => say(await clip(a.result.tex) ? 'Copied' : 'Copying is blocked here')],
    more && ['More about this', '', () => { more.hidden = false; more.open = true; more.scrollIntoView({ block: 'nearest' }); }]].filter(Boolean);
  const bar = el('div', { className: 'tools' }, a.result && copy('Copy', a.result.text));
  if (rest.length) {
    const b = el('button', { type: 'button', className: 'icon', title: 'More for this result', ariaLabel: 'More for this result', onclick: () => menu(b, rest) }, dots());
    b.setAttribute('aria-haspopup', 'menu');
    bar.append(b);
  }
  if (!lead.firstChild) lead.classList.add('none');
  if (bar.firstChild) lead.append(bar); else if (!lead.firstChild) lead.remove();
  return box;
}
/** What the page would show below the answer. A card from a file is the text of one; the picture comes back when the cell runs. */
// Powers and π in a sentence, as on the page
const { prose, because, broken, whole, knob: turner, turned, lent } = QuodCards({});
function card(c, x) {
  if (!x.kind) return el('section', { className: 'card' }, el('h3', { textContent: x.title }), el('pre', { textContent: x.text }));
  const later = (kind, text) => run([insert(index(c.data.id) + 1, kind, text)]);
  const button = (text, f, title) => { const b = el('button', { type: 'button', title }); b.append(text); b.onclick = f; return b; };
  const cards = QuodCards({
    ask: (text, q) => button(text, () => later('ask', q), 'Ask this in a new cell'),
    // A hint and the parts of a form are written into the proof itself, and the caret goes to the first line that is to be filled
    sheet: isProof(c.data) ? (text, q) => button(text, () => { rewrite(c.data.id, q); run([c.data.id], false); focusCell(c.data.id, q.indexOf('\n\n') + 1 || 'end'); }, q.split('\n').slice(-1)[0] === 'hint' ? 'One step of a proof from here' : 'Write the parts into this proof') : null,
    // The name that the cell gives to its value stays, and other lines in it are not lost
    more: r => c.data.kind === 'code' && c.data.answers.length === 1 && !/[;\n]/.test(c.data.source.trim()) ? button('Keep this in the cell', () => { seal(); edit({ op: 'source', id: c.data.id, text: (/^\s*[A-Za-z]\w*\s*=(?!=)\s*/.exec(c.data.source)?.[0] || '') + r.call }); seal(); draw(); run([c.data.id]); }, r.call) : button('Keep this in a new cell', () => later('code', r.call), r.call),
    open: code => code !== x.code && !(x.scene && x.scene.source === code) ? null : c.data.kind === 'code' ? null : button('Code in a new cell', () => later('code', code), code),
    say,
    // While cells are running the picture stays as it is
    pull: async m => pumping ? null : (await engine.ask({ pull: `${m.handle} ${m.at.join(' ')}${m.draft ? ' draft' : ''}\n${m.source}` })).out,
    turn: async m => pumping ? null : (await engine.ask({ turn: turned(m) })).out,
    draw: async m => {
      const { out } = await engine.ask({ plot: `${m.box.join(' ')}\n${m.source}`, svg: m.svg });
      if (!out || out.error) throw Error(out ? out.error : 'it was stopped');
      return out;
    },
    value: async code => { const { out } = pumping ? {} : await engine.ask({ value: code }); return out ? out.value : null; },
    rules: ALONE ? null : 'docs/rule/', // a page that was saved stands by itself
    width: () => doc.clientWidth,
    wants: () => true,
  });
  const make = cards.CARDS[x.kind];
  if (!make) return null;
  const [tools, ...body] = make(x, ''), used = tools.filter(Boolean);
  const n = el('section', { className: `card ${x.kind}` }, el('h3', { textContent: x.title }), used.length ? el('div', { className: 'tools' }, ...used) : null, el('div', { className: 'body' }, ...body.filter(Boolean)));
  // Its colours and its width are those of the page, so it is drawn when it stands there
  if (x.kind === 'plot' || x.kind === 'bars') requestAnimationFrame(() => { if (n.isConnected) cards.picture(n.lastChild, x); });
  requestAnimationFrame(() => cards.reach(n));
  return n;
}
function copy(label, text) {
  const b = el('button', { type: 'button', textContent: label });
  b.onclick = async () => {
    b.textContent = await clip(text) ? 'Copied' : 'Copying is blocked here';
    setTimeout(() => { b.textContent = label; }, 1200);
  };
  return b;
}
async function clip(text) {
  try { await navigator.clipboard.writeText(text); return true; } catch { /* not allowed on this page */ }
  const t = el('textarea', { value: text });
  document.body.append(t);
  t.select();
  const ok = document.execCommand('copy');
  t.remove();
  return ok;
}
// Shrink a wide formula before letting it scroll; all those of one drawing together, as above.
let unfit = new Set();
function fit(ns) {
  if (!unfit.size) queueMicrotask(() => {
    const all = [...unfit].filter(n => n.isConnected);
    unfit = new Set();
    for (const n of all) { n.style.fontSize = ''; whole(n); }
    for (const n of all.filter(n => n.scrollWidth > n.clientWidth + 1)) {
      let px = parseFloat(getComputedStyle(n).fontSize);
      const over = () => n.scrollWidth > n.clientWidth + 1;
      while (over() && px > 19) n.style.fontSize = `${--px}px`;
      if (over()) n.querySelectorAll('.m').forEach(broken);
      while (over() && px > 15) n.style.fontSize = `${--px}px`;
    }
    // What still does not fit fades out at the edge until it is scrolled there
    const edge = n => n.scrollLeft + n.clientWidth < n.scrollWidth - 2;
    const wide = all.map(edge);
    all.forEach((n, k) => {
      n.onscroll = () => n.classList.toggle('over', edge(n));
      n.classList.toggle('over', wide[k]);
      // Whoever has no mouse scrolls it with the arrow keys
      if (wide[k]) { n.tabIndex = 0; n.setAttribute('role', 'group'); n.setAttribute('aria-label', 'Wide formula'); }
    });
  });
  for (const n of ns) unfit.add(n);
}
function step(s) {
  return el('li', {},
    el('p', { className: 'rule' }, ...s.rule.map(p => typeof p === 'string' ? p : math(p.mathml)), s.checked ? el('span', { className: 'mark proved', title: 'This line was checked on its own' }) : null),
    el('div', { className: 'eq' }, math(s.lhs), el('span', { textContent: s.leads ? ' ⇒ ' : ' = ' }), math(s.rhs)),
    s.steps.length ? el('ol', {}, ...s.steps.map(step)) : null);
}

// ---------- the plots of the engine ----------
const NS = 'http://www.w3.org/2000/svg';
const svg = (tag, at = {}, ...kids) => { const n = document.createElementNS(NS, tag); for (const k in at) n.setAttribute(k, at[k]); n.append(...kids); return n; };
function ticks(a, b, n) {
  const raw = (b - a) / n, p = 10 ** Math.floor(Math.log10(raw));
  const st = [1, 2, 5, 10].map(k => k * p).find(k => k >= raw * 0.99);
  const out = [];
  for (let k = Math.ceil(a / st - 1e-9); k * st <= b + st * 1e-9; k++) out.push(+(k * st).toPrecision(12));
  return out;
}
const fmt = v => v === 0 ? '0' : Math.abs(v) >= 1e5 || Math.abs(v) < 1e-3 ? v.toExponential(1).replace('e+', 'e') : String(+v.toPrecision(4)).replace('-', '−');
function range(p) {
  const v = p.curves.flatMap(c => c.y.filter(y => y != null)).sort((a, b) => a - b);
  if (!v.length) return [-1, 1];
  let lo = v[0], hi = v[v.length - 1];
  // Poles and steep growth would flatten everything else, so frame the bulk of the values.
  const a = v[Math.floor(v.length * 0.08)], b = v[Math.ceil(v.length * 0.92) - 1], w = Math.max(b - a, 1e-9);
  if (hi > b + 2.5 * w) hi = b + 0.8 * w;
  if (lo < a - 2.5 * w) lo = a - 0.8 * w;
  if (hi - lo < 1e-9) { lo -= 1; hi += 1; }
  if (lo > 0 && lo < (hi - lo) * 0.5) lo = 0;
  if (hi < 0 && -hi < (hi - lo) * 0.5) hi = 0;
  const pad = (hi - lo) * 0.06;
  return [lo - pad, hi + pad];
}
const NAMES = { Integral: ['Integrand', 'Antiderivative'], Derivative: ['Function', 'Derivative'], 'Series expansion': ['Function', 'Series'], 'Tangent line': ['Curve', 'Tangent'], Solutions: ['Left side', 'Right side'] };
function plot(p, W, names) {
  const H = Math.round(Math.min(300, W * 0.62)), L = 48, R = 12, T = 10, B = 26;
  const [lo, hi] = range(p), n = p.curves[0].y.length - 1;
  const X = x => L + (x - p.from) / (p.to - p.from) * (W - L - R);
  const Y = y => T + (hi - y) / (hi - lo) * (H - T - B);
  const s = svg('svg', { viewBox: `0 0 ${W} ${H}`, role: 'img', 'aria-label': `Graph of ${p.curves.map(c => c.label).join(' and ')} for ${p.x} from ${p.from} to ${p.to}` });
  for (const t of ticks(p.from, p.to, W < 480 ? 5 : 8)) {
    s.append(svg('line', { class: t === 0 ? 'axis' : 'grid', x1: X(t), x2: X(t), y1: T, y2: H - B }), svg('text', { x: X(t), y: H - 8, 'text-anchor': 'middle' }, fmt(t)));
  }
  for (const t of ticks(lo, hi, 5)) {
    s.append(svg('line', { class: t === 0 ? 'axis' : 'grid', x1: L, x2: W - R, y1: Y(t), y2: Y(t) }), svg('text', { x: L - 7, y: Y(t) + 4, 'text-anchor': 'end' }, fmt(t)));
  }
  p.curves.forEach((c, j) => {
    let d = '', pen = false, prev = null;
    c.y.forEach((y, k) => {
      const jump = prev != null && y != null && Math.abs(y - prev) > (hi - lo) * 0.9 && y * prev < 0; // a pole, not a line
      if (y == null || jump) pen = false;
      if (y != null) {
        const cy = Math.max(-400, Math.min(700, Y(y)));
        d += `${pen ? 'L' : 'M'}${X(p.from + (p.to - p.from) * k / n).toFixed(1)} ${cy.toFixed(1)}`;
        pen = true;
      }
      prev = y;
    });
    s.append(svg('svg', { x: L, y: T, width: W - L - R, height: H - T - B, viewBox: `${L} ${T} ${W - L - R} ${H - T - B}` }, svg('path', { class: `curve s${j % 8 + 1}`, d })));
    // An open circle where a single point is missing. Notebooks saved before had none.
    for (const [x, y] of c.holes || []) if (y >= lo && y <= hi) s.append(svg('circle', { class: `ring s${j % 8 + 1}`, cx: X(x), cy: Y(y), r: 4 }, svg('title', {}, `no value at ${p.x} = ${fmt(x)}`)));
  });
  const cross = svg('line', { class: 'cross', y1: T, y2: H - B, visibility: 'hidden' });
  const dots = p.curves.map((_, j) => svg('circle', { class: `dot s${j % 8 + 1}`, r: 4.5, visibility: 'hidden' }));
  s.append(cross, ...dots);
  const cell = p.curves.map(() => el('output')), at = el('output');
  const legend = el('div', { className: 'legend' }, ...p.curves.map((c, j) => el('span', {}, el('i', { className: `key s${j % 8 + 1}` }), names ? names[j] : c.mathml ? math(c.mathml) : c.label, cell[j])), at);
  const move = k => {
    const x = p.from + (p.to - p.from) * k / n;
    cross.setAttribute('x1', X(x)); cross.setAttribute('x2', X(x)); cross.setAttribute('visibility', 'visible');
    at.textContent = `at ${p.x} = ${fmt(x)}`;
    p.curves.forEach((c, j) => {
      const y = c.y[k], on = y != null && y >= lo && y <= hi;
      cell[j].textContent = y == null ? ' undefined' : ` = ${fmt(y)}`;
      dots[j].setAttribute('visibility', on ? 'visible' : 'hidden');
      if (on) { dots[j].setAttribute('cx', X(x)); dots[j].setAttribute('cy', Y(y)); }
    });
  };
  const leave = () => { [cross, ...dots].forEach(d => d.setAttribute('visibility', 'hidden')); cell.forEach(c => { c.textContent = ''; }); at.textContent = ''; };
  let k0 = Math.round(n / 2);
  s.addEventListener('pointermove', e => {
    const r = s.getBoundingClientRect(), x = (e.clientX - r.left) / r.width * W;
    k0 = Math.max(0, Math.min(n, Math.round((x - L) / (W - L - R) * n)));
    move(k0);
  });
  s.addEventListener('pointerleave', leave);
  s.setAttribute('tabindex', '0');
  s.addEventListener('focus', () => move(k0));
  s.addEventListener('blur', leave);
  s.addEventListener('keydown', e => {
    const d = { ArrowLeft: -8, ArrowRight: 8 }[e.key];
    if (d) { e.preventDefault(); e.stopPropagation(); k0 = Math.max(0, Math.min(n, k0 + d)); move(k0); }
  });
  return el('figure', {}, legend, s);
}

// ---------- movable inputs ----------
const ICON = {
  plus: '<path d="M10 4.5v11M4.5 10h11"/>', run: '<path d="M7 5l8 5-8 5z"/>', halt: '<path d="M6.5 6.5h7v7h-7z"/>', left: '<path d="M16 10H4M9 5l-5 5 5 5"/>', right: '<path d="M4 10h12M11 5l5 5-5 5"/>', up: '<path d="M5 12l5-5 5 5"/>', down: '<path d="M5 8l5 5 5-5"/>',
  hop: '<path d="M4 10h9M9.5 6l4 4-4 4M16.5 5v10"/>',
  undo: '<path d="M7 5L3 9l4 4M3.5 9H12a4 4 0 010 8H9"/>', redo: '<path d="M13 5l4 4-4 4M16.5 9H8a4 4 0 000 8h3"/>',
};
const icon = n => { const s = svg('svg', { viewBox: '0 0 20 20', 'aria-hidden': 'true' }); s.innerHTML = ICON[n]; return s; };
function drawKnobs(c, ks) {
  const shape = JSON.stringify(ks.map(k => [k.name, k.from, k.to, k.step, k.choices, k.look, k.label]));
  ks = ks.filter(k => k.look !== 'hidden');
  c.knobs.hidden = !ks.length;
  if (c.knobShape !== shape || !c.knobs.childElementCount) {
    c.knobShape = shape;
    c.dials = ks.map(k => knob(c, k));
    c.knobs.replaceChildren(...c.dials.map(d => d.node), ...c.data.idle.length ? [el('p', { className: 'dim', textContent: `${c.data.idle.join(', ')}: this changes nothing here` })] : []);
  }
  ks.forEach((k, j) => c.dials[j].set(k.value));
}
// The parts to move are those of cards.js; what is moved here goes through the notebook, which keeps it in the file
function knob(c, k) {
  const id = c.data.id;
  return turner(k, {
    id: `k-${id}-${k.name}`, rest: seal, busy: () => pumping, change() { c.complaint = ''; },
    put: value => { slides.set(`${id} ${k.name}`, { id, name: k.name, value }); pump(); },
    more: c.data.kind === 'slider' ? el('button', { className: 'edit', type: 'button', textContent: 'Edit', title: 'Change the name, range or step', onclick: () => { c.open = true; focusCell(id); } }) : null,
  });
}

// ---------- colouring the code ----------
let KNOWN = new Map();
const own = () => new Set(S.order.flatMap(id => cells.get(id).data.sets));
function paint(c) {
  if (!c.hl || !c.hl.isConnected) return;
  const t = c.data.source, at = document.activeElement === c.area && c.area.selectionStart === c.area.selectionEnd ? c.area.selectionStart : -1;
  const pair = at < 0 ? [] : partner(t, at);
  const p = c.data.problem, bad = p && p.at != null && at < 0 ? [...t].slice(0, p.at).join('').length : -1;
  const key = JSON.stringify([t, pair, bad]);
  if (c.painted === key) return;
  c.painted = key;
  const out = [], re = /\(\*[^]*?(?:\*\)|$)|"(?:\\[^]|[^"\\])*"?|[\p{L}$][\p{L}\p{N}$]*(?:_[\p{L}\p{N}]*)*|\d[\d.]*|□|[^]/gu;
  let plain = '';
  const flush = () => { if (plain) out.push(plain); plain = ''; };
  for (const m of t.matchAll(re)) {
    const w = m[0], i = m.index;
    let k = w.startsWith('(*') ? 'c' : w[0] === '"' ? 's' : w === '□' ? 'hole' : /^[\p{L}$]/u.test(w) ? (w.includes('_') ? 'p' : KNOWN.has(w) ? 'u' : '') : '';
    if (pair.includes(i)) k = 'pair';
    if (i <= bad && bad < i + w.length) k = 'bad';
    if (k) { flush(); out.push(el('span', { className: k, textContent: w === '\n' ? ' \n' : w })); } else plain += w;
  }
  flush();
  if (bad >= t.length) out.push(el('span', { className: 'bad', textContent: ' ' }));
  c.hl.replaceChildren(...out, '\n');
}
// Positions of the bracket beside the caret and of its partner
function partner(t, at) {
  const O = '([{', C = ')]}';
  for (const i of [at - 1, at]) {
    const c = t[i], o = O.indexOf(c), k = C.indexOf(c);
    if (c == null || o < 0 && k < 0) continue;
    const d = o >= 0 ? 1 : -1;
    let depth = 0;
    for (let j = i; j >= 0 && j < t.length; j += d) {
      if (O.includes(t[j])) depth += d;
      if (C.includes(t[j])) depth -= d;
      if (depth === 0) return [i, j];
    }
  }
  return [];
}

// ---------- typing ----------
function typed(c, a) {
  grow(a);
  c.complaint = '';
  const d = c.data, t = a.value;
  if (d.kind === 'code' && t === '=') { convert(d.id, 'ask', 0, ''); return; }
  const h = d.kind === 'text' && /^(#{1,6}) $/.exec(t);
  if (h) { convert(d.id, 'heading', h[1].length, ''); return; }
  write(c, t, /[\s;]$/.test(t.slice(0, a.selectionStart)));
  suggest(c, a);
  hint(c);
}
function rewrite(id, text) { seal(); edit({ op: 'source', id, text }); seal(); }
function convert(id, kind, level, text) {
  seal();
  const list = [{ op: 'kind', id, kind, level }];
  if (isProof(cells.get(id).data)) list.push({ op: 'attr', id, name: 'look', value: null });
  if (text != null) list.push({ op: 'source', id, text });
  edit({ op: 'many', list });
  seal();
  focusCell(id);
}
let hinting = 0;
function hint(c) {
  clearTimeout(hinting);
  hinting = setTimeout(() => {
    const box = $('#reading'), a = c.area;
    if (!cells.has(c.data.id) || !writing(c)) { if (!/^(TEXTAREA|INPUT)$/.test(document.activeElement.tagName)) box.replaceChildren(); return; }
    const { kind, source } = c.data, out = [];
    if (runs(c.data) && source.trim()) {
      const r = core({ do: 'look', kind, text: source });
      const call = a && kind === 'code' && inside(source, a.selectionStart);
      if (kind === 'ask' && r.ok) out.push(el('span', { className: 'dim', textContent: 'Reads as' }), ...(r.reading ? reads(r.reading) : [r.text || '']));
      if (r.reads && !c.fx) for (const f of r.reads.slice(-3)) out.push(el('span', { className: 'm' }, ...f.map(x => x.startsWith('<') ? math(x) : ` ${x} `)));
      if (call) out.splice(0, r.wrong ? out.length : 0, el('code', { textContent: call[1] }), el('span', { className: 'dim', textContent: call[2] }));
      else if (r.wrong) out.push(el('span', { className: 'bad', textContent: r.wrong }));
    }
    box.replaceChildren(...out);
  }, 70);
}
// The built-in function whose brackets the caret is in
function inside(t, at) {
  let depth = 0;
  for (let i = at - 1; i >= 0; i--) {
    if (')]}'.includes(t[i])) depth++;
    else if ('([{'.includes(t[i]) && depth-- === 0) {
      const w = t[i] === '[' && /[\p{L}$][\p{L}\p{N}$]*$/u.exec(t.slice(0, i));
      if (w && KNOWN.has(w[0])) return KNOWN.get(w[0]);
      depth = 0;
    }
  }
  return null;
}

// ---------- completing names ----------
const list = $('#complete');
let offer = null;
function popdown() { offer?.a.removeAttribute('aria-activedescendant'); offer = null; list.hidden = true; list.replaceChildren(); }
/** The functions of the areas, which only the engine knows. Asked for once, when nothing else is computed. */
let areas = null;
function learn() {
  if (areas || pumping || engine.open || !engine.worker) return;
  areas = [];
  engine.ask({ names: true }).then(({ out }) => { areas = Array.isArray(out) ? out : null; });
}
function suggest(c, a, forced) {
  popdown();
  if (c.data.kind !== 'code' || a.selectionStart !== a.selectionEnd) return;
  const at = a.selectionStart, w = /[\p{L}$][\p{L}\p{N}$]*$/u.exec(a.value.slice(0, at));
  if (!w || w[0].length < (forced ? 1 : 2) || /[\p{L}\p{N}_]/u.test(a.value[at] || '')) return;
  const mine = [...own()].filter(n => n.startsWith(w[0]) && n !== w[0]).map(n => [n, n, 'defined in this notebook']);
  learn();
  const low = w[0].toLowerCase(), more = (areas || []).filter(n => n[0].toLowerCase().includes(low)).sort((a, b) => b[0].startsWith(w[0]) - a[0].startsWith(w[0]) || a[0].length - b[0].length);
  const known = core({ do: 'complete', prefix: w[0] }), room = 8 - Math.min(3, more.length);
  const items = [...mine, ...known.slice(0, room), ...more, ...known.slice(room)].slice(0, 8);
  if (!items.length || items.length === 1 && items[0][0] === w[0]) return;
  offer = { c, a, from: at - w[0].length, at, items, pick: 0, moved: false };
  list.replaceChildren(...items.map((it, k) => {
    const li = el('li', { id: `opt-${k}` }, el('b', { textContent: it[1] }), el('span', { textContent: it[2] }));
    li.setAttribute('role', 'option');
    li.addEventListener('pointerdown', e => { e.preventDefault(); offer.pick = k; accept(); });
    return li;
  }));
  list.hidden = false;
  say(`${items.length} suggestion${items.length > 1 ? 's' : ''}`);
  // The coloured copy under the text tells where the word stands
  const r = place(c.hl, offer.from), bottom = $('#dock').getBoundingClientRect().top || innerHeight;
  const h = list.offsetHeight, below = r.bottom + 4 + h < bottom;
  list.style.left = `${Math.max(8, Math.min(r.left + scrollX - 9, innerWidth - list.offsetWidth - 8))}px`;
  list.style.top = `${scrollY + (below ? r.bottom + 4 : r.top - h - 4)}px`;
  choose(0);
}
function place(node, at) {
  const w = document.createTreeWalker(node, NodeFilter.SHOW_TEXT);
  for (let t; (t = w.nextNode());) {
    if (at < t.length) { const r = document.createRange(); r.setStart(t, at); r.setEnd(t, at + 1); return r.getBoundingClientRect(); }
    at -= t.length;
  }
  return node.getBoundingClientRect();
}
function choose(k) {
  offer.pick = (k + offer.items.length) % offer.items.length;
  [...list.children].forEach((li, j) => { li.ariaSelected = String(j === offer.pick); });
  offer.a.setAttribute('aria-activedescendant', `opt-${offer.pick}`);
  list.children[offer.pick].scrollIntoView({ block: 'nearest' });
}
function accept() {
  const { c, a, from, at, items, pick } = offer, [name, usage] = items[pick];
  const call = usage[name.length] === '[' && a.value[at] !== '[';
  popdown();
  a.setRangeText(name + (call ? '[]' : ''), from, at, 'end');
  if (call) a.selectionStart = a.selectionEnd = a.selectionEnd - 1;
  typed(c, a);
  popdown();
  a.focus();
}

// ---------- keys ----------
const mod = e => MAC ? e.metaKey : e.ctrlKey;
const KINDS = { Digit1: ['heading', 1], Digit2: ['heading', 2], Digit3: ['heading', 3], Digit6: ['proof'], Digit7: ['text'], Digit8: ['slider'], Digit9: ['code'], Digit0: ['ask'] };
// Alt and a digit choose a kind of cell, but on many keyboards AltGr or Option and a digit write brackets
const kindKey = e => e.altKey && !e.getModifierState('AltGraph') && !/^[[\]{}|\\@~#]$/.test(e.key) && KINDS[e.code];
const writes = e => e.key.length === 1 && e.key !== ' ' && !e.metaKey && (e.altKey || e.getModifierState('AltGraph') ? !/^[a-z0-9]$/i.test(e.key) : !e.ctrlKey);
function common(e, c) {
  if (e.isComposing) return true;
  const id = c.data.id;
  if (e.key === 'Enter' && (e.shiftKey || mod(e))) {
    e.preventDefault();
    go(c);
    if (e.shiftKey) onward(id, true);
    return true;
  }
  const kind = kindKey(e);
  if (kind) { e.preventDefault(); const [k, l] = kind; if (k === 'proof') toProof(id); else convert(id, k, l, k === 'slider' && !c.data.source.trim() ? STARTS.slider : null); return true; }
  if (e.altKey && (e.key === 'ArrowUp' || e.key === 'ArrowDown')) { e.preventDefault(); shift(id, e.key === 'ArrowUp' ? -1 : 1); return true; }
  if (mod(e) && e.key.toLowerCase() === 'm') { e.preventDefault(); formula(id); return true; }
  return false;
}
// After running: into the next cell if it is waiting to be used, else to the place below
function onward(id, typing) {
  const k = index(id) + 1, n = S.order[k] && cells.get(S.order[k]);
  if (n && (n.data.kind === 'code' || n.data.kind === 'ask') && !n.node.classList.contains('closed-in')) focusCell(n.data.id, 'end');
  else if (TOUCH && !typing) document.activeElement.blur(); // but Shift+Enter comes from a keyboard, and that goes on
  else focusGap(k);
}
function shift(id, by) {
  const to = index(id) + by;
  if (to < 0 || to >= S.order.length) return;
  seal();
  edit({ op: 'move', id, to });
  seal();
  const c = cells.get(id);
  c.node.scrollIntoView({ block: 'nearest' });
  if (!c.node.contains(document.activeElement)) focusCell(id, 'end');
  settle();
}
function areaKey(e, c, a) {
  if (offer && !e.isComposing) {
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { e.preventDefault(); offer.moved = true; choose(offer.pick + (e.key === 'ArrowDown' ? 1 : -1)); return; }
    if (e.key === 'Tab' || e.key === 'Enter' && offer.moved && !e.shiftKey) { e.preventDefault(); accept(); return; }
    if (e.key === 'Escape') { e.preventDefault(); popdown(); return; }
  }
  if (common(e, c)) return;
  const id = c.data.id, t = a.value, s = a.selectionStart, flat = s === a.selectionEnd;
  const only = !e.shiftKey && !e.altKey && !mod(e) && flat;
  // The line that is finished is judged, and the next one begins
  if (e.key === 'Enter' && isProof(c.data)) { e.preventDefault(); a.setRangeText('\n', s, a.selectionEnd, 'end'); typed(c, a); if (!TOUCH) a.scrollIntoView({ block: 'nearest' }); run([id], false); return; }
  if (e.key === 'Enter' && (c.data.kind === 'ask' || c.data.kind === 'slider')) { e.preventDefault(); run([id]); if (c.data.kind === 'slider') { c.open = false; a.blur(); patch(c); } onward(id); return; }
  if (e.key === 'Enter' && c.data.kind === 'heading') { e.preventDefault(); focusGap(index(id) + 1); return; }
  if (e.key === 'Enter' && c.data.kind === 'code') {
    const line = t.slice(t.lastIndexOf('\n', s - 1) + 1, s), tab = /^ */.exec(line)[0] + (/[[{(]\s*$/.test(line) ? '  ' : '');
    if (tab) { e.preventDefault(); a.setRangeText('\n' + tab, s, a.selectionEnd, 'end'); typed(c, a); }
    return;
  }
  if (e.key === 'Escape') { e.preventDefault(); c.open = false; pick([id]); return; }
  if (e.key === 'ArrowUp' && only && firstLine(a)) { e.preventDefault(); focusGap(index(id)); return; }
  if (e.key === 'ArrowDown' && only && lastLine(a)) { e.preventDefault(); focusGap(index(id) + 1); return; }
  if (e.key === 'Backspace' && !t && flat) { e.preventDefault(); remove([id]); return; }
  if (e.key === ' ' && e.ctrlKey) { e.preventDefault(); suggest(c, a, true); return; }
  if (e.key === 'Tab' && !e.shiftKey && t.includes('□')) {
    const k = t.indexOf('□', a.selectionEnd) < 0 ? t.indexOf('□') : t.indexOf('□', a.selectionEnd);
    e.preventDefault(); a.setSelectionRange(k, k + 1);
  }
  later(() => { paint(c); });
}
// Is the caret on the first or last visible line, wrapped lines included?
function firstLine(a) { const t = a.value.slice(0, a.selectionStart); return !t.includes('\n') && height(a, t) <= height(a, 'x'); }
function lastLine(a) { const t = a.value; return !t.slice(a.selectionStart).includes('\n') && height(a, t.slice(0, a.selectionStart)) >= height(a, t); }
let ruler;
function height(a, t) {
  if (!ruler) { ruler = el('div', { ariaHidden: 'true' }); document.body.append(ruler); }
  const s = getComputedStyle(a);
  ruler.style.cssText = `position:absolute;visibility:hidden;left:0;top:0;white-space:pre-wrap;overflow-wrap:anywhere;font:${s.font};letter-spacing:${s.letterSpacing};width:${a.clientWidth}px`;
  ruler.textContent = t + '​';
  return ruler.offsetHeight;
}
function gapKey(e, at) {
  if (e.target.tagName === 'BUTTON' && (e.key === 'Enter' || e.key === ' ')) return;
  if (e.isComposing) return;
  const plain = !e.ctrlKey && !e.metaKey && !e.altKey, kind = kindKey(e);
  if (kind) { e.preventDefault(); addCell(at, ...kind); }
  else if (e.key === 'ArrowUp') { e.preventDefault(); if (at > 0) focusCell(seen(at - 1, -1), 'end'); }
  else if (e.key === 'ArrowDown') { e.preventDefault(); if (at < S.order.length) focusCell(S.order[at], 0); }
  else if (e.key === 'Backspace' && at > 0) { e.preventDefault(); pick([seen(at - 1, -1)]); }
  else if (e.key === 'Delete' && at < S.order.length) { e.preventDefault(); pick([S.order[at]]); }
  else if (e.key === 'Enter' && plain) { e.preventDefault(); insert(at, 'code'); }
  else if (e.key === '=' && plain) { e.preventDefault(); insert(at, 'ask'); }
  else if (e.key === 'Dead' || e.key === 'Process') insert(at, 'code'); // the new cell takes the accent or the composition
  else if (writes(e)) {
    e.preventDefault();
    const id = insert(at, 'code', e.key), c = cells.get(id);
    focusCell(id, 'end');
    if (c.area) suggest(c, c.area);
  }
}
// The nearest cell not hidden in a closed section
function seen(k, d) { while (k > 0 && k < S.order.length - 1 && cells.get(S.order[k]).node.classList.contains('closed-in')) k += d; return S.order[k]; }
const tail = el('div', { className: 'cell tail' }, gap(() => S.order.length));
function focusGap(k) {
  const id = S.order[k], c = id && cells.get(id);
  const g = !c ? tail.firstChild : c.node.classList.contains('closed-in') ? null : c.gap;
  if (!g) { focusGap(k + 1); return; }
  g.focus({ preventScroll: true });
  g.scrollIntoView({ block: 'nearest' });
}
/** What was never drawn has a guessed height: once it is there, its place is looked up again. */
const sight = n => { n.scrollIntoView({ block: 'nearest' }); requestAnimationFrame(() => n.isConnected && n.scrollIntoView({ block: 'nearest' })); };
function focusCell(id, at) {
  const c = cells.get(id);
  if (!c) return;
  if (c.node.classList.contains('closed-in')) unfold(id);
  if (c.data.kind === 'slider' && !c.open && !c.data.problem && at != null) { pick([id]); return; }
  if (c.fx) { c.fx.focus(at === 0 ? 'start' : 'end'); return; }
  if (c.data.kind === 'slider') { c.open = true; c.ed.hidden = false; }
  if (!runs(c.data)) { c.show.hidden = true; c.ed.hidden = false; }
  grow(c.area);
  c.area.focus({ preventScroll: true });
  const k = at === 'end' || at == null ? c.area.value.length : at;
  c.area.setSelectionRange(k, k);
  sight(c.node);
}

// ---------- whole cells ----------
let picked = [];
function pick(ids, more) {
  // A finger has no Shift: while something is selected, a tap adds a cell or lets it go
  if (TOUCH && more && ids.length === 1 && picked.includes(ids[0])) picked = picked.filter(id => id !== ids[0]);
  else picked = more ? [...new Set([...picked, ...ids])].sort((a, b) => index(a) - index(b)) : ids;
  for (const [id, c] of cells) c.node.classList.toggle('sel', picked.includes(id));
  document.body.classList.toggle('picking', picked.length > 0);
  const c = cells.get(ids[ids.length - 1]);
  if (c) { c.node.focus({ preventScroll: true }); c.node.scrollIntoView({ block: 'nearest' }); }
  say(`${picked.length} cell${picked.length > 1 ? 's' : ''} selected`);
}
function unpick() { if (picked.length) { picked = []; document.body.classList.remove('picking'); document.querySelectorAll('.cell.sel').forEach(n => n.classList.remove('sel')); } }
doc.addEventListener('keydown', e => {
  const n = e.target;
  if (!n.classList.contains('cell') || !picked.length) return;
  const c = cells.get(n.dataset.id), k = index(n.dataset.id);
  if (e.key === 'Delete' || e.key === 'Backspace') { e.preventDefault(); remove(picked); return; }
  if (mod(e) && e.key.toLowerCase() === 'a') { e.preventDefault(); const all = wider(picked), at = n.dataset.id; pick(all); cells.get(at).node.focus({ preventScroll: true }); return; }
  if (common(e, c)) return;
  if (e.key === 'Enter') { e.preventDefault(); focusCell(c.data.id); }
  if (e.key === 'Escape') { e.preventDefault(); focusGap(k + 1); }
  if (e.key === 'ArrowUp' || e.key === 'ArrowDown') {
    e.preventDefault();
    const d = e.key === 'ArrowUp' ? -1 : 1, next = k + d;
    if (!e.shiftKey) focusGap(d < 0 ? index(picked[0]) : index(picked[picked.length - 1]) + 1);
    else if (S.order[next]) {
      const id = seen(next, d);
      if (picked.includes(id)) picked = picked.filter(x => x !== c.data.id); // going back lets go of a cell
      pick([id], true);
    }
  }
  if (e.key === 'ArrowLeft' && c.data.kind === 'heading' && c.data.attrs.closed !== 'yes') fold(c.data.id);
  if (e.key === 'ArrowRight' && c.data.kind === 'heading' && c.data.attrs.closed === 'yes') fold(c.data.id);
});
const CLIP = 'web application/x-quod';
function clipCells(e, cut) {
  if (!picked.length || !document.activeElement.classList.contains('cell')) return;
  e.preventDefault();
  const ds = picked.map(id => cells.get(id).data);
  e.clipboardData.setData('text/plain', ds.map(d => d.source).join('\n\n'));
  e.clipboardData.setData(CLIP, JSON.stringify(ds.map(d => ({ kind: d.kind, level: d.level, text: d.source, attrs: d.attrs }))));
  if (cut) remove(picked);
}
document.addEventListener('copy', e => clipCells(e));
document.addEventListener('cut', e => clipCells(e, true));
function paste(e, at) {
  const own = e.clipboardData.getData(CLIP), text = e.clipboardData.getData('text/plain');
  if (!own && !text) return;
  let l = [{ kind: 'code', text }];
  try { if (own) l = JSON.parse(own); } catch { /* not ours after all */ }
  seal();
  const made = edit({ op: 'many', list: l.map((c, k) => ({ op: 'insert', at: at + k, kind: c.kind, level: c.level, text: c.text })) });
  const marks = l.flatMap((c, k) => made[k] ? Object.entries(c.attrs || {}).map(([name, value]) => ({ op: 'attr', id: made[k], name, value })) : []);
  if (marks.length) edit({ op: 'many', list: marks });
  seal();
  if (made.length) focusCell(made[made.length - 1], 'end');
}
doc.addEventListener('focusin', e => {
  const n = e.target.closest('.cell');
  document.querySelectorAll('.cell.active').forEach(x => { if (x !== n) x.classList.remove('active'); });
  if (!e.target.classList.contains('cell')) unpick();
  if (n && n !== tail && !e.target.closest('.gap')) { n.classList.add('active'); here = n.dataset.id; } else if (n) { n.classList.remove('active'); here = null; }
  if (n) dress(n);
  rails(null);
  dock();
});
doc.addEventListener('focusout', () => later(keys));
$('#sheet').addEventListener('pointerover', e => { if (e.pointerType !== 'mouse') return; const n = e.target.closest('#doc > .cell'); if (n && n !== tail && n.dataset.id !== over) { dress(n); rails(n.dataset.id); } });
$('#sheet').addEventListener('pointerleave', () => rails(null));
new ResizeObserver(() => rails()).observe(doc);
// A tap beside the cells puts the one in use away
// (the page may have moved under the finger that began to edit: then nothing is put away)
document.addEventListener('click', e => { if (!here || writing(active() || {}) || e.target.closest('.cell, .pop, #dock, #bar, #palette, #about, #rails, #complete, #banner, dialog') || !e.target.isConnected) return; cells.get(here)?.node.classList.remove('active'); here = null; unpick(); rails(null); dock(); });
let here = null; // the cell the reader is in
const active = () => here && cells.has(here) ? cells.get(here) : null;

// ---------- the formula editor ----------
// A row is { it: [character or box], up: box }; a box is { t: kind, k: [rows], row }.
const SLOTS = { frac: [0, 1], sup: [0], sqrt: [0], root: [1, 0], int: [0, 1], dint: [2, 3, 0, 1], sum: [1, 2, 3, 0], prod: [1, 2, 3, 0], lim: [1, 2, 0], der: [1, 0], abs: [0] };
const PAIRS = { frac: [[0, 1]], dint: [[3, 2]], sum: [[3, 2], [3, 1]], prod: [[3, 2], [3, 1]] };
const SIZE = { frac: 2, sup: 1, sqrt: 1, root: 2, int: 2, dint: 4, sum: 4, prod: 4, lim: 3, der: 2, abs: 1, mat: 4 };
const slots = b => SLOTS[b.t] || b.k.map((_, k) => k);
const newRow = (it, up) => { const r = { it, up }; for (const x of it) if (x.t) x.row = r; return r; };
const newBox = (t, k = [], w) => { const b = { t, w, row: null, k: [] }; b.k = Array.from({ length: Math.max(k.length, k.length ? 0 : SIZE[t]) }, (_, j) => newRow(k[j] || [], b)); return b; };
const thaw = l => l.flatMap(x => typeof x === 'string' ? [...x] : [newBox(x.t, x.k.map(thaw), x.w)]);
const freeze = r => { const o = []; for (const x of r.it) if (x.t) o.push({ t: x.t, w: x.w, k: x.k.map(freeze) }); else if (typeof o[o.length - 1] === 'string') o[o.length - 1] += x; else o.push(x); return o; };
const word = /[\p{L}\p{N}$.]/u;
function spell(r) {
  if (!r.it.some(x => x !== ' ')) return '□';
  let o = '';
  const wrap = t => /^[\p{L}\p{N}$.]+$|^□$/u.test(t) ? t : `(${t})`;
  r.it.forEach((x, k) => {
    if (!x.t) { if (k && r.it[k - 1].t && word.test(x)) o += ' '; o += x; return; }
    const s = x.k.map(spell), raised = r.it[k + 1] && r.it[k + 1].t === 'sup';
    let t;
    switch (x.t) {
      case 'sup': o += (o.trim() ? '' : '□') + '^' + wrap(s[0]); return;
      case 'frac': t = s.map(t => /^[\p{L}\p{N}$.]+\^[\p{L}\p{N}$.]+$/u.test(t) ? t : wrap(t)).join('/'); if (raised || /[/^]\s*$/.test(o)) t = `(${t})`; break;
      case 'sqrt': t = `Sqrt[${s[0]}]`; break;
      case 'root': t = `(${s[0]})^(1/${wrap(s[1])})`; if (raised) t = `(${t})`; break;
      case 'int': t = `Integrate[${s[0]}, ${s[1]}]`; break;
      case 'dint': t = `Integrate[${s[0]}, {${s[1]}, ${s[2]}, ${s[3]}}]`; break;
      case 'sum': t = `Sum[${s[0]}, {${s[1]}, ${s[2]}, ${s[3]}}]`; break;
      case 'prod': t = `Product[${s[0]}, {${s[1]}, ${s[2]}, ${s[3]}}]`; break;
      case 'lim': t = `Limit[${s[0]}, ${s[1]} -> ${s[2]}]`; break;
      case 'der': t = `D[${s[0]}, ${s[1]}]`; break;
      case 'abs': t = `Abs[${s[0]}]`; break;
      default: { const rows = []; for (let j = 0; j < s.length; j += x.w) rows.push(`{${s.slice(j, j + x.w).join(', ')}}`); t = `{${rows.join(', ')}}`; }
    }
    // Side by side means multiplied
    o += (o && (word.test(o[o.length - 1]) || r.it[k - 1].t) ? ' ' : '') + t;
  });
  return o;
}
const drafts = new Map(); // formulas with empty boxes cannot be read back from their text
class Formula {
  constructor(c) {
    this.c = c;
    this.trap = el('textarea', { className: 'trap', autocapitalize: 'off', autocomplete: 'off', spellcheck: false, value: ' ' });
    this.view = el('span');
    this.node = el('div', { className: 'fx' }, this.trap, this.view);
    this.text = null;
    this.set(c.data.source);
    this.node.addEventListener('pointerdown', e => { e.preventDefault(); this.click(e); });
    this.trap.addEventListener('focus', () => { this.node.classList.add('live'); this.draw(); hint(c); });
    this.trap.addEventListener('blur', () => { this.node.classList.remove('live'); hint(c); later(() => { if (cells.has(c.data.id)) patch(c); }); });
    this.trap.addEventListener('input', () => {
      const v = this.trap.value;
      this.trap.value = ' ';
      this.trap.setSelectionRange(1, 1);
      if (!v) this.back(); else for (const x of v.slice(1)) this.type(x === '\n' ? ' ' : x);
      this.change();
    });
    this.trap.addEventListener('keydown', e => this.key(e));
  }
  set(text) {
    this.text = text;
    const d = drafts.get(text), r = d ? { row: d } : text.trim() ? core({ do: 'boxes', text }) : { row: [] };
    if (r.error) { later(() => { if (cells.has(this.c.data.id)) edit({ op: 'attr', id: this.c.data.id, name: 'look', value: null }); }); this.root = newRow([...text], null); } else this.root = newRow(thaw(r.row), null);
    this.row = this.root;
    this.i = this.root.it.length;
    this.draw();
  }
  change() {
    this.text = this.root.it.length ? spell(this.root) : '';
    if (drafts.size > 300) drafts.clear();
    drafts.set(this.text, freeze(this.root));
    this.draw();
    write(this.c, this.text);
    hint(this.c);
  }
  focus(at) {
    if (at) { this.row = this.root; this.i = at === 'start' ? 0 : this.root.it.length; if (at === 'end') { const h = this.holes()[0]; if (h) { this.row = h; this.i = 0; } } }
    this.trap.focus({ preventScroll: true });
    this.trap.setSelectionRange(1, 1);
    this.draw();
    this.c.node.scrollIntoView({ block: 'nearest' });
  }
  holes() { const o = [], go = r => { if (!r.it.length && r.up) o.push(r); for (const x of r.it) if (x.t) slots(x).forEach(k => go(x.k[k])); }; go(this.root); return o; }
  // ---- changes
  put(x) { if (x.t) x.row = this.row; this.row.it.splice(this.i++, 0, x); }
  // The factor to the left of the caret, taken out
  grab() {
    let j = this.i, depth = 0;
    const it = this.row.it;
    while (j > 0) {
      const x = it[j - 1];
      if (!x.t) {
        if (')]}'.includes(x)) depth++;
        else if ('([{'.includes(x)) { if (!depth) break; depth--; } else if (!depth && /[\s+\-−=<>≤≥≠,;*·→:|&!/]/.test(x)) break;
      }
      j--;
    }
    const got = it.splice(j, this.i - j);
    this.i = j;
    // (x + 1) loses the parentheses that the fraction bar replaces
    if (got[0] === '(' && got[got.length - 1] === ')') { let d = 0; if (got.every((x, k) => { if (x === '(') d++; if (x === ')') d--; return d > 0 || k === got.length - 1; })) return got.slice(1, -1); }
    return got;
  }
  box(t, w) {
    const b = newBox(t, [], t === 'mat' ? w || 2 : undefined);
    if (t === 'frac') b.k[0] = newRow(this.grab(), b);
    this.put(b);
    const s = slots(b).find(k => !b.k[k].it.length);
    // Sums and integrals read best when written from the function outwards
    const k = ['dint', 'sum', 'prod', 'int', 'lim', 'der'].includes(t) ? 0 : s;
    this.row = b.k[k];
    this.i = 0;
  }
  type(x) {
    if (x === '/') { this.box('frac'); return; }
    if (x === '^') {
      const p = this.row.it[this.i - 1];
      if (p && p.t === 'sup') this.left(); else if (p) this.box('sup');
      return;
    }
    if (x === ' ' && this.row.up && ['sup', 'frac', 'sqrt', 'root'].includes(this.row.up.t) && this.i === this.row.it.length && this.i) { this.right(); return; }
    if (x === '√') { this.box('sqrt'); return; }
    this.put(x);
    // Sqrt[ opens a root sign
    const w = this.row.it.slice(Math.max(0, this.i - 5), this.i).join('');
    if (w === 'Sqrt[' && this.i === this.row.it.length) { this.row.it.splice(this.i - 5, 5); this.i -= 5; this.box('sqrt'); }
  }
  back() {
    if (this.i > 0) {
      const x = this.row.it[this.i - 1];
      if (!x.t) { this.row.it.splice(--this.i, 1); return; }
      this.row = x.k[slots(x)[slots(x).length - 1]];
      this.i = this.row.it.length;
      if (x.k.every(r => !r.it.length)) this.unwrap(x);
      return;
    }
    if (this.row.up) this.unwrap(this.row.up);
  }
  // Take a box away and keep what was in it
  unwrap(b) {
    const r = b.row, j = r.it.indexOf(b), all = slots(b).flatMap(k => b.k[k].it);
    for (const x of all) if (x.t) x.row = r;
    r.it.splice(j, 1, ...all);
    this.row = r;
    this.i = j;
  }
  // ---- moving
  out(d) {
    const b = this.row.up, s = slots(b), k = s.indexOf(b.k.indexOf(this.row)) + d;
    if (k >= 0 && k < s.length) { this.row = b.k[s[k]]; this.i = d > 0 ? 0 : this.row.it.length; } else { this.row = b.row; this.i = b.row.it.indexOf(b) + (d > 0 ? 1 : 0); }
    return true;
  }
  right() {
    const x = this.row.it[this.i];
    if (x === undefined) return this.row.up ? this.out(1) : false;
    if (x.t) { this.row = x.k[slots(x)[0]]; this.i = 0; } else this.i++;
    return true;
  }
  left() {
    if (!this.i) return this.row.up ? this.out(-1) : false;
    const x = this.row.it[this.i - 1];
    if (x.t) { const s = slots(x); this.row = x.k[s[s.length - 1]]; this.i = this.row.it.length; } else this.i--;
    return true;
  }
  vertical(d) {
    for (let r = this.row; r.up; r = r.up.row) {
      const b = r.up, k = b.k.indexOf(r);
      let to = -1;
      if (b.t === 'mat') { to = k + d * b.w; if (to < 0 || to >= b.k.length) to = -1; } else for (const [hi, lo] of PAIRS[b.t] || []) { if (d > 0 && k === hi) { to = lo; break; } if (d < 0 && k === lo) to = hi; }
      if (to >= 0) {
        const x = this.caret ? this.caret.getBoundingClientRect().left : 0;
        this.row = b.k[to];
        this.i = 0;
        this.near(x);
        return true;
      }
      if (b.t === 'sup' && d > 0) { this.row = b.row; this.i = b.row.it.indexOf(b); return true; }
    }
    const x = this.row.it[this.i - 1];
    if (d < 0 && x && x.t === 'sup') { this.row = x.k[0]; this.i = this.row.it.length; return true; }
    return false;
  }
  near(x) {
    let best = 1e9;
    for (const n of this.view.querySelectorAll('[data-i]')) {
      if (n._row !== this.row) continue;
      const b = n.getBoundingClientRect();
      for (const [p, at] of [[b.left, 0], [b.right, 1]]) if (Math.abs(p - x) < best) { best = Math.abs(p - x); this.i = +n.dataset.i + at; }
    }
  }
  click(e) {
    // The innermost row under the pointer, then the nearest place in it
    let r = e.target.closest ? e.target.closest('.row') : null;
    this.row = r && r._row || this.root;
    this.i = this.row.it.length;
    this.near(e.clientX);
    this.focus();
  }
  key(e) {
    if (e.isComposing) return;
    const id = this.c.data.id;
    if (common(e, this.c)) return;
    const go = (ok, gapAt) => { e.preventDefault(); if (ok) this.draw(); else focusGap(gapAt); };
    if (e.ctrlKey && !e.altKey && ['2', '6', '/'].includes(e.key)) { e.preventDefault(); if (e.key === '2') this.box('sqrt'); else this.type(e.key === '6' ? '^' : '/'); this.change(); return; }
    if (e.key === 'ArrowRight') go(this.right(), index(id) + 1);
    else if (e.key === 'ArrowLeft') go(this.left(), index(id));
    else if (e.key === 'ArrowUp') go(this.vertical(-1), index(id));
    else if (e.key === 'ArrowDown') go(this.vertical(1), index(id) + 1);
    else if (e.key === 'Home') { this.i = 0; go(true); }
    else if (e.key === 'End') { this.i = this.row.it.length; go(true); }
    else if (e.key === 'Tab' && !e.shiftKey && this.holes().length) {
      const hs = this.holes(), k = hs.indexOf(this.row);
      if (k === hs.length - 1 && k >= 0) { this.row = this.root; this.i = this.root.it.length; } else { this.row = hs[k + 1]; this.i = 0; }
      go(true);
    } else if (e.key === 'Escape') { e.preventDefault(); pick([id]); } else if (e.key === 'Enter') e.preventDefault();
    else if (e.key === 'Backspace') { e.preventDefault(); if (!this.root.it.length) { remove([id]); return; } this.back(); this.change(); } else if (e.key === 'Delete') { e.preventDefault(); if (this.right()) { this.back(); this.change(); } }
  }
  // ---- drawing
  draw() {
    this.caret = el('span', { className: 'caret' });
    this.view.replaceChildren(this.drawRow(this.root));
    this.trap.setAttribute('aria-label', `Formula ${this.text || 'empty'}`);
    if (this.node.classList.contains('live')) this.caret.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  }
  drawRow(r) {
    const n = el('span', { className: 'row' });
    n._row = r;
    const at = k => { if (this.row === r && this.i === k) n.append(this.caret); };
    if (!r.it.length && r.up) { at(0); n.append(el('span', { className: 'hole' })); return n; }
    r.it.forEach((x, k) => {
      at(k);
      let m;
      if (x.t) m = this.drawBox(x);
      else {
        // One letter is a variable; a word is a name
        const letter = /\p{L}/u.test(x) && x !== 'π', near = [r.it[k - 1], r.it[k + 1]].some(y => y && !y.t && /[\p{L}\p{N}]/u.test(y) && !/^\d$/.test(y));
        m = el('span', { className: `ch${letter && !near ? ' v' : ''}${/[+\-=<>≤≥≠→]/.test(x) ? ' op' : ''}`, textContent: { '*': '·', '-': '−' }[x] || x });
      }
      m.dataset.i = k;
      m._row = r;
      n.append(m);
    });
    at(r.it.length);
    return n;
  }
  drawBox(b) {
    const k = b.k.map(r => this.drawRow(r)), s = (c, ...x) => el('span', { className: c }, ...x);
    const big = (sign, above, below) => s('sign', above || '', el('b', { textContent: sign }), s('row', ...below));
    switch (b.t) {
      case 'frac': return s('frac', ...k);
      case 'sup': return s('sup', ...k);
      case 'abs': return s('big', '|', k[0], '|');
      case 'sqrt': case 'root': {
        const g = svg('svg', { viewBox: '0 0 10 20', preserveAspectRatio: 'none' }, svg('path', { d: 'M0 12l2.4-1.4L6 19.4 10 .7', fill: 'none', stroke: 'currentColor', 'stroke-width': 1.5, 'vector-effect': 'non-scaling-stroke' }));
        if (k[1]) k[1].classList.add('deg');
        return s('rad', k[1] || '', g, k[0]);
      }
      case 'int': return s('big int', s('sign', el('b', { textContent: '∫' })), k[0], el('span', { className: 'ch v', textContent: ' d' }), k[1]);
      case 'dint': return s('big int', s('sign', el('b', { textContent: '∫' }), s('lims', k[3], k[2])), k[0], el('span', { className: 'ch v', textContent: ' d' }), k[1]);
      case 'sum': return s('big', big('∑', k[3], [k[1], '=', k[2]]), k[0]);
      case 'prod': return s('big', big('∏', k[3], [k[1], '=', k[2]]), k[0]);
      case 'lim': return s('big', s('sign', el('span', { className: 'ch', textContent: 'lim' }), s('row', k[1], '→', k[2])), k[0]);
      case 'der': return s('big', s('frac', el('span', { className: 'row' }, 'd'), s('row', 'd', k[1])), k[0]);
      default: { const m = s('mat', ...k); m.style.gridTemplateColumns = `repeat(${b.w}, auto)`; return m; }
    }
  }
}
function formula(id) {
  const c = cells.get(id);
  if (!c || c.data.kind !== 'code') return;
  const on = c.data.attrs.look !== 'formula';
  if (on && c.data.source.trim()) {
    const r = core({ do: 'boxes', text: c.data.source });
    if (r.error) { complain(id, `This can't be shown as a formula. ${r.error}`); return; }
  }
  seal();
  edit({ op: 'attr', id, name: 'look', value: on ? 'formula' : null });
  seal();
  focusCell(id, 'end');
}

// ---------- the palette ----------
const m = s => `<math>${s}</math>`, O = '<mi class="o">□</mi>';
const PALETTE = [
  ['frac', 'Fraction', m(`<mfrac>${O}${O}</mfrac>`), '□/□'],
  ['sup', 'Power', m(`<msup>${O}${O}</msup>`), '^□'],
  ['sqrt', 'Square root', m(`<msqrt>${O}</msqrt>`), 'Sqrt[□]'],
  ['root', 'Other root', m(`<mroot>${O}${O}</mroot>`), '□^(1/□)'],
  ['int', 'Integral', m(`<mo>∫</mo>${O}`), 'Integrate[□, x]'],
  ['dint', 'Integral with limits', m(`<msubsup><mo>∫</mo>${O}${O}</msubsup>`), 'Integrate[□, {x, □, □}]'],
  ['sum', 'Sum', m(`<munderover><mo>∑</mo>${O}${O}</munderover>`), 'Sum[□, {k, □, □}]'],
  ['prod', 'Product', m(`<munderover><mo>∏</mo>${O}${O}</munderover>`), 'Product[□, {k, □, □}]'],
  ['der', 'Derivative', m('<mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac>'), 'D[□, x]'],
  ['lim', 'Limit', m('<mi>lim</mi>'), 'Limit[□, x -> □]'],
  ['mat', 'Matrix', m(`<mrow><mo>(</mo><mtable><mtr><mtd>${O}</mtd><mtd>${O}</mtd></mtr><mtr><mtd>${O}</mtd><mtd>${O}</mtd></mtr></mtable><mo>)</mo></mrow>`), '{{□, □}, {□, □}}'],
  ['abs', 'Absolute value', m(`<mrow><mo>|</mo>${O}<mo>|</mo></mrow>`), 'Abs[□]'],
];
const SIGNS = [['π', 'Pi'], ['∞', 'Infinity'], ['E', 'E, the base of the natural logarithm'], ['I', 'I, the square root of −1'], ['≤', 'At most'], ['≥', 'At least'], ['≠', 'Not equal'], ['→', 'Goes to'], ['α', 'alpha'], ['β', 'beta'], ['θ', 'theta'], ['λ', 'lambda']];
const pal = $('#palette');
{
  const b = (t, label, inner, f) => { const n = el('button', { type: 'button', title: label, ariaLabel: label }); if (inner.startsWith('<')) n.innerHTML = inner; else n.textContent = inner; n.addEventListener('pointerdown', e => e.preventDefault()); n.addEventListener('click', f); return n; };
  pal.append(
    el('div', {}, ...PALETTE.map(([t, l, i, s]) => b(t, l, i, () => stamp(t, s)))),
    el('div', { className: 'signs' }, ...SIGNS.map(([c, l]) => b(c, l, c, () => stamp(null, c)))));
}
function stamp(t, text) {
  let c = active();
  // A formula needs a cell to live in; an empty code cell becomes one
  if (!c || c.data.kind !== 'code') c = cells.get(insert(c ? index(here) + 1 : S.order.length, 'code', '', undefined, { look: 'formula' }));
  else if (!c.fx && !c.data.source.trim()) { formula(c.data.id); c = cells.get(c.data.id); }
  if (c.fx) {
    if (t === 'sup') c.fx.type('^'); else if (t) c.fx.box(t); else c.fx.type(text);
    c.fx.change();
    c.fx.focus();
    return;
  }
  const a = c.area, from = a.selectionStart;
  a.setRangeText(text, from, a.selectionEnd, 'end');
  typed(c, a);
  popdown();
  a.focus();
  const k = text.indexOf('□');
  if (k >= 0) a.setSelectionRange(from + k, from + k + 1);
}
function palette(on) {
  if (on && innerWidth < 1500 && !$('#about').hidden) $('#about-toggle').click(); // there is room for one of the two
  pal.hidden = !on;
  document.body.classList.toggle('pal', on);
  $('#palette-toggle').ariaExpanded = String(on);
  keys();
  // On a phone it lies over the lower part of the page
  root.style.setProperty('--palette', on && innerWidth <= 720 ? `${pal.offsetHeight}px` : '0px');
  later(near);
}

// ---------- the line at the bottom ----------
function dock() {
  const st = $('#state'), c = active(), all = S.order.map(id => cells.get(id).data);
  const b = (t, f, title) => { const n = el('button', { type: 'button', textContent: t, title: title || '' }); n.addEventListener('pointerdown', e => e.preventDefault()); n.onclick = f; return n; };
  const out = [];
  const old = all.filter(d => d.status === 'stale').length, left = halted ? all.filter(d => runs(d) && ['new', 'stale'].includes(d.status) && d.source.trim()).length : 0;
  busy(S.busy);
  if (S.busy) {
    const k = all.filter(d => d.status === 'running' || d.status === 'queued').length;
    if (k > 1) out.push(el('span', { className: 'late', textContent: `Running, ${k} cells left` }));
  } else if (left) out.push(el('span', { textContent: `${left} cell${left > 1 ? 's' : ''} not run` }), b('Run the rest', () => runAll(false)));
  else if (old) out.push(el('span', { textContent: `${old} cell${old > 1 ? 's' : ''} out of date` }), b('Run', () => runAll(false)));
  else if (!stored) out.push(el('span', { textContent: 'Not saved in this browser' }));
  if (st.textContent !== out.map(n => n.textContent).join('')) st.replaceChildren(...out);
  keys();
}
/** While cells run for longer than a moment, the button that runs them stops them. */
let turning = 0;
function busy(on) {
  const b = $('#run-all');
  if (on === b.classList.contains('stop')) { clearTimeout(turning); turning = 0; return; }
  if (turning) return;
  turning = setTimeout(() => { turning = 0; if (S.busy === on) { b.classList.toggle('stop', on); b.textContent = on ? 'Stop' : 'Run all'; b.title = on ? 'Stop the engine (Ctrl+.)' : 'Run every cell, from the top'; } }, on ? 150 : 0);
}
function stop() { halted = true; engine.stop('Stopped.'); }

// ---------- the row above the keyboard of a phone ----------
/** While a cell is edited: what is far away on such a keyboard. For a cell that is only in use: what can be done with it. */
let row = '';
function keys() {
  const bar = $('#keys');
  if (!TOUCH) return;
  const c = active(), at = document.activeElement, types = c && writing(c);
  if (c && (types || c.node.contains(at) || picked.length)) { /* it stays in use while a menu is open */ } else if (c && at.closest?.('.pop')) return;
  const kind = !c ? '' : types ? `type ${c.data.kind} ${!!c.fx}` : picked.length ? `pick ${picked.length}` : `use ${c.data.kind}`;
  if (row === kind + (c ? c.data.id : '') && pal.hidden === !bar.querySelector('[aria-pressed="true"]')) return;
  row = kind + (c ? c.data.id : '');
  bar.hidden = !c;
  if (!c) { bar.replaceChildren(); return; }
  const id = c.data.id;
  const k = (name, face, f, cls = '') => {
    const b = el('button', { type: 'button', className: cls, title: name, ariaLabel: name });
    b.append(ICON[face] ? icon(face) : face);
    for (const e of ['pointerdown', 'mousedown']) b.addEventListener(e, x => x.preventDefault()); // the keyboard stays open
    b.onclick = f;
    return b;
  };
  const more = k('More for this cell', dots(), () => cellMenu(more, cells.get(id)), 'end');
  more.setAttribute('aria-haspopup', 'menu');
  const done = () => { go(c); document.activeElement.blur(); };
  let list;
  if (types && c.fx) {
    const f = (name, face, g) => k(name, face, () => { g(c.fx); c.fx.change(); c.fx.focus(); }), to = (name, face, key) => k(name, face, () => c.fx.key({ key, preventDefault() {} }));
    list = [to('Left', 'left', 'ArrowLeft'), to('Right', 'right', 'ArrowRight'), to('Next empty box', 'hop', 'Tab'), f('Fraction', '/', x => x.type('/')), f('Power', '^', x => x.type('^')), f('Square root', '√', x => x.type('√')), f('Parentheses', '( )', x => { x.type('('); x.type(')'); x.left(); }), f('Comma', ',', x => x.type(',')), to('Up', 'up', 'ArrowUp'), to('Down', 'down', 'ArrowDown')];
  } else if (types) {
    const put = (name, face, a, z = '') => k(name, face, () => wrap(c, a, z)), move = (name, face, d) => k(name, face, () => { const a = c.area, p = Math.max(0, Math.min(a.value.length, (d < 0 ? a.selectionStart : a.selectionEnd) + d)); a.setSelectionRange(p, p); popdown(); paint(c); });
    const arrows = [move('Left', 'left', -1), move('Right', 'right', 1)];
    if (!runs(c.data)) list = [...arrows, put('Bold', '**', '**', '**'), put('Italics', '*', '*', '*'), put('Formula', '$', '$', '$'), put('List', '-', '- '), put('Link', '[ ]', '[', ']()')];
    else {
      const hop = k('Complete the name, or go to the next empty box', 'hop', () => {
        const t = c.area.value, h = t.indexOf('□', c.area.selectionEnd);
        if (offer) accept();
        else if (t.includes('□')) { const p = h < 0 ? t.indexOf('□') : h; c.area.setSelectionRange(p, p + 1); } else if (c.data.kind === 'code') suggest(c, c.area, true);
      });
      const square = put('Square brackets', '[ ]', '[', ']'), round = put('Parentheses', '( )', '(', ')');
      list = [put('Power', '^', '^'), round, square, put('Divided by', '/', '/'), put('Equals', '=', '='), put('Comma', ',', c.data.kind === 'code' ? ', ' : ','), ...arrows, hop, ...c.data.kind === 'code' ? [put('Braces', '{ }', '{', '}')] : [], put('Greater', '>', '>'), put('Less', '<', '<'), put('Plus', '+', '+'), put('Minus', '-', '-')];
    }
  } else if (picked.length) list = [el('span', { className: 'dim', textContent: `${picked.length} selected` }), k('Select the section around it', 'Section', () => pick(wider(picked))), k('Delete what is selected', 'Delete', () => remove(picked)), k('Let go of the selection', 'Done', () => { unpick(); row = ''; keys(); })];
  else list = [k('Edit this cell', 'Edit', () => { if (c.data.kind === 'slider') c.open = true; focusCell(id); })];
  if (types) list.push(k('More formulas', '∑', () => palette(pal.hidden)));
  if (types) list[list.length - 1].setAttribute('aria-pressed', String(!pal.hidden));
  bar.setAttribute('aria-label', types ? 'Keys for typing' : 'This cell');
  const first = picked.length && !types ? k('Run what is selected', 'run', () => run(picked.filter(id => runs(cells.get(id).data)))) : runs(c.data) && c.data.kind !== 'slider' ? k('Run this cell', 'run', done, 'go') : types ? k('Done', 'Done', () => document.activeElement.blur(), 'word') : null;
  const strip = el('div', {}, ...list), edge = strip.onscroll = () => strip.classList.toggle('over', strip.scrollLeft + strip.clientWidth < strip.scrollWidth - 2);
  bar.replaceChildren(...first ? [first] : [], strip, ...picked.length > 1 ? [] : [more]);
  edge();
}
/** Writes at the caret, around what is selected. */
function wrap(c, a, z) {
  const t = c.area, s = t.selectionStart, e = t.selectionEnd, in_ = t.value.slice(s, e);
  t.setRangeText(a + in_ + z, s, e, 'end');
  if (z) t.setSelectionRange(s + a.length, s + a.length + in_.length);
  typed(c, t);
  t.focus({ preventScroll: true });
}
// The keyboard of a phone lies over the page, or makes it smaller: what is fixed to the lower edge stays above it
const root = document.documentElement, view = window.visualViewport;
let low = -1;
function above() {
  const k = !view || view.scale > 1.01 ? 0 : Math.max(0, Math.round(innerHeight - view.height - view.offsetTop));
  if (k === low) return;
  low = k;
  root.style.setProperty('--keyboard', `${k}px`);
  if (k) later(near);
}
/** What is being written stays in sight, whatever opens at the lower edge. */
function near() { const c = active(); if (c && writing(c)) c.ed.scrollIntoView({ block: 'nearest' }); }
if (view) for (const e of ['resize', 'scroll']) view.addEventListener(e, above);
new ResizeObserver(([e]) => { root.style.setProperty('--dock', `${Math.round(e.borderBoxSize?.[0]?.blockSize ?? 0)}px`); if (TOUCH) near(); }).observe($('#dock'));
addEventListener('scroll', () => document.body.classList.toggle('scrolled', scrollY > 4), { passive: true });

function cellMenu(at, c) {
  const id = c.data.id, k = index(id), kinds = [['Code', 'code'], ['Question in words', 'ask'], ['Slider', 'slider'], ['Text', 'text'], ['Title', 'heading', 1], ['Section', 'heading', 2], ['Subsection', 'heading', 3]];
  const keys = { code: '9', ask: '0', slider: '8', text: '7' };
  const now = isProof(c.data) ? 'Proof, line by line' : kinds.find(([, kd, l]) => kd === c.data.kind && (!l || l === c.data.level))?.[0];
  const fitted = [
    ['Proof, line by line', 'Alt+6', () => toProof(id), isProof(c.data)],
    ...kinds.map(([t, kd, l]) => [t, `Alt+${l || keys[kd]}`, () => convert(id, kd, l, kd === 'slider' && !c.data.source.trim() ? STARTS.slider : null), t === now]),
  ];
  menu(at, [
    c.data.kind === 'slider' && ['Edit the slider', '', () => { c.open = true; focusCell(id); }],
    c.data.kind === 'heading' && !c.fold.hidden && [c.data.attrs.closed === 'yes' ? 'Unfold this section' : 'Fold this section', '← →', () => fold(id)],
    c.data.kind === 'code' && [c.fx ? 'Show as code' : 'Show as formula', `${MOD}M`, () => formula(id)],
    ['Kind of cell', now || '', fitted],
    null,
    k > 0 && ['Move up', 'Alt+↑', () => shift(id, -1)],
    k < S.order.length - 1 && ['Move down', 'Alt+↓', () => shift(id, 1)],
    ['Add a cell below', '', () => insert(k + 1, 'code')],
    null,
    ['Select this cell', 'Esc', () => pick([id])],
    ['Select this section', `Esc, ${MOD}A`, () => pick(wider([id]))],
    ['Delete', 'Esc, Del', () => remove([id])],
  ]);
}

// ---------- menus ----------
let popped = null;
function menu(at, items) {
  if (popped) { const same = popped.at === at; closeMenu(); if (same) return; }
  const ul = el('ul', { className: 'pop' }), back = document.activeElement;
  ul.setAttribute('role', 'menu');
  /** A list, or one that opened out of a row of it and leads back there. */
  const fill = (items, from) => {
    const checks = items.some(i => i && i[3] !== undefined);
    ul.replaceChildren();
    if (from) items = [['Back', '', items0, undefined, '', 'back'], null, ...items];
    for (const i of items) {
      if (i === false) continue;
      if (!i) { ul.append(el('hr')); continue; }
      const [t, k, f, on, small, cls] = i, sub = Array.isArray(f);
      const b = el('button', { type: 'button', className: `${cls || (checks ? 'opt' : '')}${on ? ' on' : ''}${sub && !cls ? ' sub' : ''}` }, el('span', { textContent: t }, small ? el('small', { textContent: small }) : null), k ? el('kbd', { textContent: k }) : null);
      b.setAttribute('role', on !== undefined ? 'menuitemradio' : 'menuitem');
      if (on !== undefined) b.ariaChecked = String(!!on);
      if (sub && !cls) b.setAttribute('aria-haspopup', 'menu');
      b.addEventListener('pointerdown', e => e.preventDefault());
      b.onclick = () => { if (sub) { fill(f, cls ? null : t); (cls && [...ul.querySelectorAll('button')].find(b => b.firstChild.textContent === from) || ul.querySelector('button')).focus({ preventScroll: true }); } else { closeMenu(); f(); } };
      ul.append(el('li', { role: 'none' }, b));
    }
    const r = at.getBoundingClientRect(), top = view?.offsetTop || 0, end = top + (view?.height || innerHeight), up = r.top - top > (end - top) / 2;
    ul.style.maxHeight = `${Math.max(160, up ? r.top - top - 14 : end - r.bottom - 12)}px`;
    ul.style.left = `${Math.max(8, Math.min(r.right - ul.offsetWidth, innerWidth - ul.offsetWidth - 8))}px`;
    ul.style.top = up ? `${Math.max(top + 8, r.top - ul.offsetHeight - 6)}px` : `${r.bottom + 4}px`;
  };
  const items0 = items;
  document.body.append(ul);
  popped = { ul, at, back };
  fill(items);
  at.ariaExpanded = 'true';
  ul.addEventListener('keydown', e => {
    const bs = [...ul.querySelectorAll('button')], j = bs.indexOf(document.activeElement), d = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (d) { e.preventDefault(); bs[(j + d + bs.length) % bs.length].focus(); }
    if (e.key === 'Home' || e.key === 'End') { e.preventDefault(); bs[e.key === 'Home' ? 0 : bs.length - 1].focus(); }
    if (e.key === 'ArrowRight' && bs[j]?.classList.contains('sub') || e.key === 'ArrowLeft' && bs[0].classList.contains('back')) { e.preventDefault(); bs[e.key === 'ArrowRight' ? j : 0].click(); }
    if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); closeMenu(true); }
    if (e.key === 'Tab') closeMenu(true);
  });
  ul.querySelector('button').focus({ preventScroll: true });
}
function closeMenu(back) {
  if (!popped) return;
  const p = popped;
  popped = null;
  p.at.ariaExpanded = 'false';
  if (p.back && p.back.isConnected && (back || p.ul.contains(document.activeElement))) p.back.focus({ preventScroll: true });
  p.ul.remove();
}
document.addEventListener('pointerdown', e => { if (popped && !popped.ul.contains(e.target) && !popped.at.contains(e.target)) closeMenu(); });

// ---------- files ----------
let handle = null, stored = true, storing = 0, KEY = 'quod.notebook', changed = false;
function store() {
  changed = true;
  clearTimeout(storing);
  storing = setTimeout(storeNow, 500);
}
function storeNow() {
  clearTimeout(storing);
  if (!changed) return;
  changed = false;
  let ok = keep.set(KEY, core({ do: 'export', format: 'quod' }).text);
  // Results can be computed again; the text cannot
  if (!ok) ok = keep.set(KEY, core({ do: 'export', format: 'source' }).text);
  if (ok !== stored) { stored = ok; dock(); }
}
addEventListener('pagehide', storeNow);
// Two tabs share one draft, and the later change wins.
addEventListener('storage', e => { if (e.key === KEY && e.newValue) banner('This notebook has also been changed in another tab. Only the tab changed last is kept here. Save a file to keep this one.'); });
document.addEventListener('visibilitychange', () => { if (document.hidden) storeNow(); });
addEventListener('beforeunload', e => { storeNow(); if (!stored) e.preventDefault(); });
async function save(name, mime, text, again) {
  const ext = name.slice(name.lastIndexOf('.'));
  if (window.showSaveFilePicker) {
    try {
      const h = again && handle || await showSaveFilePicker({ suggestedName: name, types: [{ accept: { [mime]: [ext] } }] });
      const w = await h.createWritable();
      await w.write(text);
      await w.close();
      if (again) handle = h;
      banner(`Saved ${h.name}.`, [], 2500);
      return;
    } catch (e) { if (e.name === 'AbortError') return; }
  }
  const url = URL.createObjectURL(new Blob([text], { type: mime }));
  const a = el('a', { href: url, download: name });
  document.body.append(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 30000);
  banner(`Saved ${name} to your downloads.`, [], 4000);
}
/** The texts this very page was made of. They are read when it opens and kept, as the modules are: saving needs no connection
    and nothing from the server, which may have another version by then. */
let made = null;
const texts = () => made ??= (async () => {
  const text = async f => { const r = await fetch(f); if (!r.ok) throw new Error(`${f} could not be read`); return r.text(); };
  const all = async fs => (await Promise.all(fs.map(text))).join('\n');
  const [shell, style, app] = await Promise.all([text('notebook.html'), all(['cards.css', 'notebook.css']), all(['plot.js', 'plot3d.js', 'cards.js', 'notebook.js'])]);
  return { shell, style, app };
})().catch(e => { made = null; throw e; });
/** The tables that this notebook has needed, a line for each: name and content. */
const kept = () => [...engine.packs].map(([n, b]) => `${n} ${send(b, 'nb_squeeze')}`).join('\n');
async function savePage(again) {
  seal();
  banner('Packing the notebook and its engine into one page…');
  await new Promise(r => setTimeout(r, 30));
  try {
    let parts;
    if (ALONE) parts = { shell: unhide(part('quod-shell').textContent), style: part('quod-style').textContent, app: APP, core: part('quod-core').textContent, engine: part('quod-engine').textContent, rest: part('quod-rest').textContent, packs: kept() };
    else await engine.start();
    await engine.whole();
    parts ??= { ...await texts(), core: send(engine.core, 'nb_squeeze'), engine: send(engine.wasm, 'nb_squeeze'), rest: send(engine.rest, 'nb_squeeze'), packs: kept() };
    const r = core({ do: 'pack', parts });
    if (r.error) throw new Error(r.error);
    await save(r.name, 'text/html', r.text, again);
  } catch (e) { banner(`The page could not be made. ${e.message}`); }
}
function saveAs(format, again) { seal(); const r = core({ do: 'export', format }); save(r.name, r.mime, r.text, again); }
const saveMain = () => ALONE ? savePage(true) : saveAs('quod', true);
// `back`: the notebook that was here can be brought back.
// `theirs`: a file that somebody may have been sent. Nothing in it runs before the reader says so.
function openText(name, text, back = true, theirs = false) {
  const old = back && S.order.length ? core({ do: 'export', format: 'quod' }).text : null;
  const s = core({ do: 'open', name, text });
  if (s.error) { banner(`${name} could not be opened. ${s.error}`); return false; }
  if (pumping) engine.stop('');
  fresh(s, theirs);
  handle = null;
  const from = { MathematicaNotebook: 'Mathematica notebook', MathematicaPackage: 'Wolfram Language file', Jupyter: 'Jupyter notebook', Markdown: 'Markdown file' }[s.source];
  const undo = old && old !== text && act('Bring back the one before', () => { if (openText('The notebook before', old)) store(); });
  const go = theirs && unfinished() && act('Run all', () => runAll(false));
  banner(go ? `${S.title || name} is open. Some cells have no result yet, and nothing runs by itself.` : from ? `Read from a ${from}.` : s.notes.length ? 'Opened with remarks.' : undo ? `${name === 'new.quod' ? 'New notebook' : S.title || name} is open.` : '', s.notes, go || s.notes.length ? 0 : 30000, go, undo);
  passing = !go && !s.notes.length; // it goes when the work begins; the menu still leads back
  if (undo) before = old;
  return true;
}
const unfinished = () => S.order.some(id => ['new', 'stale'].includes(cells.get(id).data.status));
function fresh(s, theirs = false) {
  for (const c of cells.values()) if (c.node) c.node.remove();
  cells.clear();
  group.key = here = null;
  engine.stop('');
  core({ do: 'restart' });
  draw(s);
  scrollTo(0, 0);
  // Cells without results compute themselves; saved results stay as they were saved
  if (!theirs && S.mode === 'reactive' && unfinished()) runAll(false);
  aged();
}
const picker = el('input', { type: 'file', accept: '.quod,.nb,.wl,.wls,.m,.ipynb,.md,.markdown,.html,.htm,.txt', hidden: true });
document.body.append(picker);
picker.addEventListener('change', async () => { const f = picker.files[0]; picker.value = ''; if (f && openText(f.name, await f.text(), true, true)) store(); });
addEventListener('dragover', e => { if (e.dataTransfer.types.includes('Files')) e.preventDefault(); });
addEventListener('drop', async e => {
  const f = e.dataTransfer.files[0];
  if (!f) return;
  e.preventDefault();
  if (!picker.accept.split(',').some(x => f.name.toLowerCase().endsWith(x))) return lend([...e.dataTransfer.files]);
  if (openText(f.name, await f.text(), true, true)) store();
});
// A file of data that somebody chooses can be read by the calculations of this notebook, that one and no other. It stays in
// the memory of this page: the notebook keeps what was worked out of it, and not the file.
const data = el('input', { type: 'file', multiple: true, hidden: true });
document.body.append(data);
data.addEventListener('change', () => { const l = [...data.files]; data.value = ''; lend(l); });
async function lend(files) {
  const ids = [], notes = [];
  for (const f of files) {
    if (f.size > 1 << 26) { banner(`${f.name} is larger than 67 MB, which is more than this page takes.`); continue; }
    try {
      const { name, bytes, said } = await lent(f);
      engine.files.set(name, bytes);
      engine.worker?.postMessage({ lend: name, bytes });
      ids.push(insert(S.order.length, 'ask', `open ${name}`));
      if (said) notes.push(said);
    } catch (e) { banner(e.message); }
  }
  if (!ids.length) return;
  banner('Calculations here can read this file and no other. It stays on this device and is not saved with the notebook.', notes, 12000);
  run(ids);
}
let hiding = 0, passing = false, before = null;
const act = (t, f) => el('button', { type: 'button', textContent: t, onclick: () => { $('#banner').hidden = true; f(); } });
function banner(text, notes = [], ms = 0, ...acts) {
  clearTimeout(hiding);
  passing = false;
  const b = $('#banner');
  b.hidden = !text;
  b.replaceChildren(el('span', { textContent: text }), notes.length ? el('ul', {}, ...notes.map(t => el('li', { textContent: t }))) : '', ...acts.filter(Boolean), el('button', { type: 'button', textContent: 'Close', onclick: () => { b.hidden = true; } }));
  if (ms) hiding = setTimeout(() => { b.hidden = true; }, ms);
}

// ---------- the bar ----------
$('#undo').append(icon('undo'));
$('#redo').append(icon('redo'));
$('#undo').onclick = () => rewind('undo');
$('#redo').onclick = () => rewind('redo');
$('#menu').append(dots());
$('#run-all').onclick = e => { if (!$('#run-all').classList.contains('stop')) runAll(true); else if (e.detail < 2) stop(); }; // a second click of two was meant for the other one
$('#palette-toggle').addEventListener('pointerdown', e => e.preventDefault());
// Whoever came with the keyboard goes on in the panel, and Escape leads back
$('#palette-toggle').onclick = e => { palette(pal.hidden); if (!pal.hidden && !e.detail) pal.querySelector('button').focus(); };
for (const n of [pal, $('#palette-toggle')]) n.addEventListener('keydown', e => { if (e.key === 'Escape' && !pal.hidden) { e.preventDefault(); palette(false); $('#palette-toggle').focus(); } });
if (ALONE) { $('.brand').removeAttribute('href'); $('#docs-link').hidden = true; } // there is no Ask page next to a saved file
$('#title').addEventListener('input', e => { edit({ op: 'title', text: e.target.value }); });
$('#title').addEventListener('change', seal);
$('#skip').onclick = () => $('.cell').focus();
$('#title').addEventListener('keydown', e => { if (e.key === 'Enter') focusGap(0); });
const bare = () => S.meta.code === 'hidden';
const mode = m => { seal(); edit({ op: 'mode', mode: m }); seal(); core({ do: 'restart' }); draw(); };
const options = () => [
  ['Keep results up to date', '', () => { mode('reactive'); runAll(false); }, S.mode === 'reactive', 'A change runs every cell that depends on it'],
  ['Mathematica order', '', () => mode('sequential'), S.mode === 'sequential', 'Cells run when you run them, one after another'],
  null,
  [bare() ? 'Show the code again' : 'Page without code', '', () => { seal(); edit({ op: 'code', show: bare() ? 'yes' : '' }); seal(); }, bare(), 'Text, inputs and results, for somebody who only uses it'],
  null,
  ...[['As the system', ''], ['Light', 'light'], ['Dark', 'dark']].map(([t, v]) => [t, '', () => { keep.set('quod.theme', v); theme(); }, (keep.get('quod.theme') || '') === v]),
  null,
  ...[20, LONG].map(s => [s < 60 ? `Stop a step after ${s} seconds` : `Stop a step after ${s / 60} minutes`, '', () => keep.set('quod.limit', s), limit() === s]),
  null,
  ['Forget all results and restart', '', () => { engine.stop(''); core({ do: 'restart' }); runAll(true); }],
];
const exports_ = () => [
  ALONE ? ['Save as a .quod file', '', () => saveAs('quod')] : ['Save as one web page', '', () => savePage(false), undefined, 'Opens anywhere, offline, with the engine inside'],
  ['Save without results', '', () => saveAs('source')],
  null,
  ['Export a page to read', '.html', () => saveAs('html')],
  ['Export Markdown', '.md', () => saveAs('md')],
  ['Export LaTeX', '.tex', () => saveAs('tex')],
  ['Export Jupyter', '.ipynb', () => saveAs('ipynb')],
  ['Export Wolfram Language', '.wl', () => saveAs('wl')],
];
$('#menu').onclick = e => {
  // What has no room in the bar of a phone stands here
  const narrow = !$('#palette-toggle').checkVisibility(), beside = $('#about-toggle');
  menu(e.currentTarget, [
    ['New', '', () => { if (openText('new.quod', 'quod notebook 1\n')) { store(); focusGap(0); } }],
    before && ['Bring back the one before', '', () => { if (openText('The notebook before', before)) store(); }],
    ['Open…', `${MOD}O`, () => picker.click()],
    ['Read a data file…', '', () => data.click(), undefined, 'A table, a text or a picture. It stays on this device'],
    null,
    ALONE ? ['Save this page', `${MOD}S`, () => savePage(true)] : ['Save', `${MOD}S`, () => saveAs('quod', true)],
    ['Save as, export', '', exports_()],
    ['Print…', `${MOD}P`, () => print()],
    ['Find and replace…', FIND, seek],
    null,
    narrow && ['Formulas', '', () => palette(pal.hidden)],
    narrow && !beside.hidden && ['Help', '', () => beside.click()],
    ['Options', '', options()],
    ['Keyboard', 'F1', help],
    ...ALONE ? [] : [null, ['Ask a question', '', () => { location.href = './'; }], ['Documentation', '', () => { window.open('docs/index.html', '_blank', 'noopener'); }]],
  ]);
};
const dark = matchMedia('(prefers-color-scheme: dark)');
function theme() { document.documentElement.dataset.theme = keep.get('quod.theme') || (dark.matches ? 'dark' : 'light'); }
dark.addEventListener('change', theme);
// Paper is white. Pictures repaint themselves when the theme changes
addEventListener('beforeprint', () => { root.dataset.theme = 'light'; });
addEventListener('afterprint', theme);
theme();
const FIND = MAC ? '⌥⌘F' : 'Ctrl+H';
const KEYS = [
  ['Shift+Enter', 'Run the cell and go on'], [`${MOD}Enter`, 'Run the cell and stay'], ['=', 'At the start of a cell: ask in words'], ['↑ ↓', 'Between cells; typing there adds a cell'],
  ['Esc', 'Select the whole cell, then: Enter edits, Delete removes, Shift+↑ ↓ selects more'], [`${MOD}A`, 'With a cell selected: the section around it'], ['Alt+↑ ↓', 'Move the cell'], ['Alt+1 2 3', 'Title, section, subsection'],
  ['Alt+6 7 8 9 0', 'Proof, text, slider, code, question'], [`${MOD}M`, 'Code as a formula, and back'], ['/ ^ Space', 'In a formula: fraction, power, step out'], ['Tab', 'Next empty box; accept a suggestion'],
  ['Ctrl+Space', 'Suggest names'], [FIND, 'Find and replace; F3 goes to the next'], ...ALONE ? [] : [['F1', 'In a name: the page about it'], ['?Plot', 'As a cell: the page about Plot']], ['Ctrl+.', 'Stop'], [`${MOD}Z`, 'Undo'], [`${MOD}S`, 'Save'],
];
function help() {
  const d = $('#help');
  d.replaceChildren(el('h2', { textContent: 'Keyboard' }), el('dl', {}, ...KEYS.flatMap(([k, t]) => [el('dt', {}, el('kbd', { textContent: k })), el('dd', { textContent: t })])),
    el('p', { textContent: '% stands for the last result, %% for the one before it, %3 for Out[3].' }), el('button', { className: 'tool', type: 'button', textContent: 'Close', onclick: () => d.close() }));
  d.showModal();
}
addEventListener('keydown', e => {
  const k = e.key.toLowerCase();
  if (e.key === 'F1') { e.preventDefault(); help(); }
  if (e.ctrlKey && e.key === '.' || MAC && e.metaKey && e.key === '.') { e.preventDefault(); if (S.busy) stop(); }
  if (!mod(e) || e.altKey) return;
  if (k === 's') { e.preventDefault(); saveMain(); }
  if (k === 'o') { e.preventDefault(); picker.click(); }
  if (k === 'z' || k === 'y') { e.preventDefault(); rewind(k === 'y' || e.shiftKey ? 'redo' : 'undo'); }
});

// ---------- find and replace ----------
let hit = null; // the place that is shown: { id, from, to }
function hits() {
  const t = $('#find-text').value, word = '[\\p{L}\\p{N}$]';
  if (!t) return [];
  const what = t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'), r = new RegExp($('#find-whole').checked ? `(?<!${word})${what}(?!${word})` : what, 'gu');
  return S.order.flatMap(id => [...cells.get(id).data.source.matchAll(r)].map(m => ({ id, from: m.index, to: m.index + m[0].length })));
}
function seek() {
  const d = $('#find'), at = document.activeElement, t = at?.value?.slice?.(at.selectionStart, at.selectionEnd);
  if (!d.open) d.show();
  hit = null;
  if (t && !t.includes('\n') && doc.contains(at)) $('#find-text').value = t;
  $('#find-text').select();
  count();
}
function count(done) {
  const l = hits(), k = hit ? l.findIndex(h => h.id === hit.id && h.from === hit.from) : -1;
  $('#find-count').textContent = done || (!$('#find-text').value ? '' : !l.length ? 'Not found' : k < 0 ? `${l.length} found` : `${k + 1} of ${l.length}`);
  for (const b of ['#find-next', '#find-one', '#find-all']) $(b).disabled = !l.length;
}
/** To the next place behind the one that is shown, or behind the caret; after the last comes the first. */
function next() {
  const l = hits(), c = active(), from = hit || c && c.area && { id: c.data.id, from: c.area.selectionStart - 1 };
  hit = from && l.find(h => index(h.id) > index(from.id) || h.id === from.id && h.from > from.from) || l[0] || null;
  if (hit) { focusCell(hit.id); cells.get(hit.id).area?.setSelectionRange(hit.from, hit.to); }
  count();
}
function replaceIn(l) {
  const by = $('#find-by').value, ids = [...new Set(l.map(h => h.id))];
  seal();
  edit({ op: 'many', list: ids.map(id => ({ op: 'source', id, text: l.filter(h => h.id === id).reduceRight((t, h) => t.slice(0, h.from) + by + t.slice(h.to), cells.get(id).data.source) })) });
  seal();
}
$('#find-text').oninput = $('#find-whole').onchange = () => { hit = null; count(); };
$('#find-next').onclick = next;
$('#find-one').onclick = () => {
  const now = hit && hits().find(h => h.id === hit.id && h.from === hit.from);
  if (now) { replaceIn([now]); hit = { id: now.id, from: now.from + $('#find-by').value.length - 1 }; }
  next();
};
$('#find-all').onclick = () => { const l = hits(); replaceIn(l); hit = null; count(`${l.length} replaced`); };
$('#find-close').onclick = () => { $('#find').close(); if (hit) focusCell(hit.id); };
$('#find').onkeydown = e => {
  if (e.key === 'Escape') { e.preventDefault(); $('#find-close').click(); }
  if (e.key === 'Enter' && e.target.tagName === 'INPUT') { e.preventDefault(); (e.target.id === 'find-by' ? $('#find-one') : $('#find-next')).click(); }
};
addEventListener('keydown', e => {
  if (MAC ? e.metaKey && e.altKey && e.code === 'KeyF' : e.ctrlKey && !e.altKey && e.key.toLowerCase() === 'h') { e.preventDefault(); seek(); }
  if (e.key === 'F3' && $('#find').open) { e.preventDefault(); next(); }
});

// ---------- start ----------
const STARTER = `quod notebook 1
title: A first notebook
mode: reactive

--- heading h1 level=1
A swinging pendulum

--- text t1
Everything on this page is live. ${TOUCH ? 'Drag the slider. Tap a formula to change it, then press the triangle that appears beside it.' : 'Drag the slider. Click a formula to change it, then press the triangle beside it or **Shift+Enter**.'} Every cell that depends on it follows, and no other.

--- slider s1
L = 1 from 0.2 to 3 step 0.1

--- text t2
A pendulum of length $L$ metres swings with the angular frequency $\\omega = \\sqrt{g/L}$.

--- code c1
g = 981/100

--- code c2
w = Sqrt[g/L]

--- code c3
Plot[Cos[w t], {t, 0, 10}]

--- heading h2 level=2
The time for one swing

--- code c4 look=formula
2 Pi/w

--- code c5
N[%, 12]

--- heading h3 level=2
Any question in words

--- ask a1
integrate 1/(x^4 + 1)
`;
/** A formula that the Ask page sends along in the address. */
const sent = () => { try { return ALONE ? '' : decodeURIComponent((location.hash.match(/^#code=(.*)/s) || ['', ''])[1]); } catch { return ''; } };
/** The tutorial that the documentation opens. */
const lesson = () => (/^#open=([a-z\d-]+)$/.exec(location.hash) || [])[1] || null;
const opened = lesson();
function receive() {
  if (lesson() !== opened) { location.reload(); return; }
  const code = sent();
  if (!code) return;
  history.replaceState(null, '', location.pathname); // so that a reload does not add it again
  run([insert(S.order.length, 'code', code)]);
}
/** While something is on its way that the page waits for, the line at the lower edge says so. */
const since = performance.now();
let shown = 0;
function loading(what, far) {
  const st = $('#loading');
  clearTimeout(shown);
  if (!what) { st.textContent = ''; return; }
  const f = () => { st.textContent = `Loading ${what}${far ? `, ${far}` : ''}`; };
  if (st.textContent || performance.now() - since > 700) f(); else shown = setTimeout(f, 700); // nothing flickers for what is there at once
}
/** Before the notebook is there, its buttons have nothing to work on. */
const off = on => ['#run-all', '#menu', '#palette-toggle'].forEach(s => { $(s).disabled = on; });
(async () => {
  try {
    off(true);
    loading('the notebook', '');
    engine.core = await load('notebook.wasm', far => loading('the notebook', far));
    nb = (await WebAssembly.instantiate(engine.core, {})).instance.exports;
    loading('');
    off(false);
    for (const l of ALONE ? part('quod-packs').textContent.split('\n').filter(Boolean) : []) { const [n, t] = l.split(' '); engine.packs.set(n, inflate(unbase64(t))); }
    // What is written stands there now; the engine comes behind it, and the cells wait for that
    engine.start().catch(e => banner(`The engine could not be loaded. ${e.message}`));
  } catch (e) {
    loading('');
    banner(`The notebook could not start. ${e.message}`);
    return;
  }
  KNOWN = new Map(core({ do: 'builtins' }).map(b => [b[0], b]));
  tail.firstChild.dress();
  doc.append(tail);
  let text = STARTER, draft = null;
  const course = ALONE ? null : lesson();
  if (course) {
    // A tutorial is worked through under a name of its own, so that the notebook that is kept here stays as it is
    KEY = `quod.tutorial.${course}`;
    const r = await fetch(`docs/tutorial/${course}.quod`).catch(() => null);
    const first = r?.ok ? await r.text() : null;
    text = keep.get(KEY) || first;
    if (text) banner('This is a tutorial. What you change stays in this browser.', [], 0, first && text !== first && act('Start it again', () => { openText(`${course}.quod`, first); store(); }), act('My own notebook', () => { location.hash = ''; }));
    else { banner('This tutorial could not be loaded.', [], 0, act('My own notebook', () => { location.hash = ''; })); text = 'quod notebook 1\n'; KEY = 'quod.tutorial.none'; }
  } else if (ALONE) {
    text = unhide(part('quod-document').textContent.replace(/^\n/, ''));
    // Changes made here earlier are kept in this browser under the name of this very page
    let h = 2166136261;
    for (let i = 0; i < text.length; i++) h = Math.imul(h ^ text.charCodeAt(i), 16777619);
    KEY = `quod.page.${(h >>> 0).toString(16)}.${text.length}`;
    draft = keep.get(KEY);
  } else text = keep.get(KEY) || (sent() ? 'quod notebook 1\n' : text);
  if (!openText('notebook.quod', text)) openText('notebook.quod', 'quod notebook 1\n', false);
  changed = false;
  clearTimeout(storing);
  if (draft && draft !== text) {
    banner('You changed this notebook here before without saving the page.', [], 0, act('Bring the changes back', () => openText('draft.quod', draft)), act('Forget them', () => keep.drop(KEY)));
  }
  receive();
  addEventListener('hashchange', receive);
  if (!ALONE) {
    texts().catch(() => {}); // asked again when somebody saves
    if (navigator.serviceWorker && isSecureContext) navigator.serviceWorker.register('sw.js').catch(() => { /* it works without */ });
    document.body.append(el('script', { src: 'help.js' }));
  }
  document.documentElement.dataset.ready = 'yes';
})();
