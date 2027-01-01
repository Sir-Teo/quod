// Runs the engine off the main thread, so that a long computation can be stopped by ending this worker.
// The page compiles the engine once and sends it here, so a new worker starts at once.
'use strict';
importScripts('join.js');
let wasm, trouble = null;
class Missing extends Error {}
// Parts of the engine and tables lie beside it, one file each, and are fetched when a question comes to them. The worker waits
// on the spot, so that nothing has to be asked again. Their names have a number made of the content: a file never belongs to
// another engine, and a copy that is kept is always the right one (sw.js).
function fetched(file, what) {
  postMessage({ waiting: true });
  const r = new XMLHttpRequest();
  r.open('GET', file, false);
  r.responseType = 'arraybuffer';
  r.timeout = 60000;
  try { r.send(); } catch { /* no connection */ }
  postMessage({ waiting: false });
  if (r.status === 404) throw new Missing('Quod was renewed on the server since this page was opened. Reload the page.');
  if (r.status !== 200) throw new Missing(`This question needs ${what} that is not on this device yet. Ask again when there is a connection.`);
  return new Uint8Array(r.response);
}
/** What `data` has: the core and what unpacks the parts, and the parts that were fetched for an earlier worker. */
const begin = ({ core, tool, parts }) => QuodJoin({
  core, tool, parts,
  get: name => fetched(`parts/${name}.part`, 'a part of the engine'),
  pack: name => fetched(`packs/${name}.pack`, 'a table'),
  fresh: (part, module) => postMessage({ part, module }),
});
const enc = new TextEncoder(), dec = new TextDecoder();
function input(b) {
  const p = wasm.quod_input(b.length);
  new Uint8Array(wasm.memory.buffer, p, b.length).set(b);
}
function call(name, text, arg) {
  input(enc.encode(text));
  const r = wasm[name](arg);
  const n = new DataView(wasm.memory.buffer).getUint32(r, true);
  return JSON.parse(dec.decode(new Uint8Array(wasm.memory.buffer, r + 4, n)));
}
/** Who asks: the date, the language, and the time for a question about other places. */
const head = (today, locale) => `${today} ${locale} ${Math.floor(Date.now() / 1000)}`;
const failed = (id, e) => postMessage({ id, crash: String(e && e.message || e), missing: e instanceof Missing });
// The cards of a page follow one by one. In between, a new question can take over.
let asked = 0;
function cards(id) {
  if (id !== asked) return;
  try {
    const { card, more } = call('quod_ask_next', '', 100);
    if (card) postMessage({ id, card, more });
    if (more) setTimeout(cards, 0, id);
    else postMessage({ id, done: true });
  } catch (e) { failed(id, e); }
}
const KINDS = {
  /** A question. Definitions made by earlier ones are forgotten: the same address always gives the same page. */
  ask({ id, text, today, locale }) {
    asked = id;
    wasm.quod_reset();
    const t = performance.now();
    const out = call('quod_ask', `${head(today, locale)}\n${text}`);
    postMessage({ id, out, ms: performance.now() - t });
    if (out.more) setTimeout(cards, 0, id);
  },
  /** How the text would be read, while it is typed. What would take long to settle is read as a formula, without computing. */
  reading({ id, text, today, locale }) {
    const { reading } = call('quod_ask_reading', `${head(today, locale)}\n${text}`);
    const p = reading ? null : call('quod_preview', text);
    postMessage({ id, reading, formula: p && p.ok ? p.reading : null });
  },
  /** An input of a result was moved, or a button in it pressed. */
  turn({ id, text }) { postMessage({ id, ...call('quod_turn', text) }); },
  /** A page as a document. It is asked again with all its cards, because the engine may have answered another question since. */
  report({ id, text, today, locale, format }) {
    wasm.quod_reset();
    if (call('quod_ask', `${head(today, locale)}\n${text}`).more) while (call('quod_ask_next', '', 100).more);
    postMessage({ id, ...call('quod_report', format) });
  },
  /** A handle of a drawing was dragged to a place in its markup. */
  pull({ id, source, handle, at, draft }) {
    postMessage({ id, ...call('quod_pull', `${handle} ${at.join(' ')}${draft ? ' draft' : ''}\n${source}`) });
  },
  /** A file that somebody chose, for calculations to read: `lend(name, bytes)`; without bytes it is taken back. */
  lend({ name, bytes }) {
    const n = enc.encode(bytes ? `${name}\n` : name), b = new Uint8Array(n.length + (bytes ? bytes.length : 0));
    b.set(n);
    if (bytes) b.set(bytes, n.length);
    input(b);
    wasm.quod_lend();
  },
  /** What a call gives, as text, without disturbing the page. */
  value({ id, code }) { postMessage({ id, ...call('quod_value', code) }); },
  /** A picture drawn again, for another window or as SVG. */
  plot({ id, source, box, svg }) {
    postMessage({ id, ...call('quod_plot', `${box.join(' ')}\n${source}`, svg ? 1 : 0) });
  },
};
onmessage = ({ data }) => {
  if (data.core) { try { wasm = begin(data); } catch (e) { trouble = e; } return; }
  try { if (trouble) throw trouble; KINDS[data.kind](data); } catch (e) { failed(data.id, e); }
};
