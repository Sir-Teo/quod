// Runs the engine off the main thread, so a long computation can be stopped.
let wasm;
const enc = new TextEncoder(), dec = new TextDecoder();
const ready = fetch('quod.wasm')
  .then(r => { if (!r.ok) throw new Error('quod.wasm is missing. Run scripts/build-web.sh.'); return r.arrayBuffer(); })
  .then(b => WebAssembly.instantiate(b, {}))
  .then(m => { wasm = m.instance.exports; });
function call(name, text, arg) {
  const b = enc.encode(text);
  const p = wasm.quod_input(b.length);
  new Uint8Array(wasm.memory.buffer, p, b.length).set(b);
  const r = wasm[name](arg);
  const n = new DataView(wasm.memory.buffer).getUint32(r, true);
  return JSON.parse(dec.decode(new Uint8Array(wasm.memory.buffer, r + 4, n)));
}
// The cards of a page follow one by one. In between, a new question can take over.
let asked = 0;
function cards(id) {
  if (id !== asked) return;
  try {
    const { card, more } = call('quod_ask_next', '', 100);
    if (card) postMessage({ id, card, more });
    if (more) setTimeout(cards, 0, id);
    else postMessage({ id, done: true });
  } catch (e) {
    postMessage({ id, crash: String(e && e.message || e) });
  }
}
onmessage = async ({ data }) => {
  try {
    await ready;
    const t = performance.now();
    if (data.kind === 'ask') {
      asked = data.id;
      const out = call('quod_ask', `${data.today || ''} ${data.locale || ''}\n${data.text}`);
      postMessage({ id: data.id, out, ms: performance.now() - t });
      if (out.more) setTimeout(cards, 0, data.id);
      return;
    }
    const out = call(data.kind === 'preview' ? 'quod_preview' : 'quod_answer', data.text);
    postMessage({ id: data.id, out, ms: performance.now() - t });
  } catch (e) {
    postMessage({ id: data.id, crash: String(e && e.message || e) });
  }
};
