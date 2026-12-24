// Runs the engine off the main thread, so that a long computation can be stopped by ending this worker.
// The page compiles the engine once and sends it here, so a new worker starts at once.
'use strict';
let wasm, ready;
// The engine comes in two halves: `core.wasm` has what everyday questions need, `rest.wasm` everything else. The page sends
// the second one when it has it. `waited`: seconds spent on fetching, which are not computing time.
let rest, waited = 0, at = 0;
class Missing extends Error {}
function more() {
  if (!rest) {
    // A question is being computed and cannot wait for a message, so the file is fetched here and now
    const t = performance.now();
    if (at) postMessage({ id: at, waiting: true });
    try {
      const r = new XMLHttpRequest();
      r.open('GET', 'rest.wasm', false);
      r.responseType = 'arraybuffer';
      r.send();
      if (r.status !== 200) throw new Error(r.status);
      rest = new WebAssembly.Module(r.response);
    } catch { throw new Missing('This question needs a part of the engine that could not be loaded. Ask again when there is a connection.'); }
    waited += performance.now() - t;
    if (at) postMessage({ id: at, waiting: false });
  }
  try { new WebAssembly.Instance(rest, { core: wasm }); } catch { throw new Missing('Quod was renewed on the server since this page was opened. Reload the page.'); }
}
// WebAssembly has no clock of its own. With this one the engine stops by itself after ten seconds and says so.
const HOST = { env: { quod_now: () => (performance.now() - waited) / 1000, quod_load: more } };
const enc = new TextEncoder(), dec = new TextDecoder();
function call(name, text, arg) {
  const b = enc.encode(text);
  const p = wasm.quod_input(b.length);
  new Uint8Array(wasm.memory.buffer, p, b.length).set(b);
  const r = wasm[name](arg);
  const n = new DataView(wasm.memory.buffer).getUint32(r, true);
  return JSON.parse(dec.decode(new Uint8Array(wasm.memory.buffer, r + 4, n)));
}
const failed = (id, e) => postMessage({ id, crash: String(e && e.message || e), missing: e instanceof Missing });
// The cards of a page follow one by one. In between, a new question can take over.
let asked = 0;
function cards(id) {
  if (id !== asked) return;
  at = id;
  try {
    const { card, more } = call('quod_ask_next', '', 100);
    if (card) postMessage({ id, card, more });
    if (more) setTimeout(cards, 0, id);
    else postMessage({ id, done: true });
  } catch (e) { failed(id, e); }
  at = 0;
}
const KINDS = {
  /** A question. Definitions made by earlier ones are forgotten: the same address always gives the same page. */
  ask({ id, text, today, locale }) {
    asked = at = id;
    wasm.quod_reset();
    const t = performance.now();
    const out = call('quod_ask', `${today} ${locale}\n${text}`);
    postMessage({ id, out, ms: performance.now() - t });
    if (out.more) setTimeout(cards, 0, id);
  },
  /** How the text would be read, while it is typed. What would take long to settle is read as a formula, without computing. */
  reading({ id, text, today, locale }) {
    const { reading } = call('quod_ask_reading', `${today} ${locale}\n${text}`);
    const p = reading ? null : call('quod_preview', text);
    postMessage({ id, reading, formula: p && p.ok ? p.reading : null });
  },
  /** A handle of a drawing was dragged to a place in its markup. */
  pull({ id, source, handle, at }) {
    postMessage({ id, ...call('quod_pull', `${handle} ${at.join(' ')}\n${source}`) });
  },
  /** A picture drawn again, for another window or as SVG. */
  plot({ id, source, box, svg }) {
    postMessage({ id, ...call('quod_plot', `${box.join(' ')}\n${source}`, svg ? 1 : 0) });
  },
};
onmessage = async ({ data }) => {
  if (data.rest) rest = data.rest;
  if (data.wasm) ready = WebAssembly.instantiate(data.wasm, HOST).then(m => { wasm = m.exports; });
  if (!data.kind) return;
  try { await ready; KINDS[data.kind](data); } catch (e) { failed(data.id, e); }
  at = 0;
};
