// Runs the engine off the main thread, so a long computation can be stopped.
let wasm;
const enc = new TextEncoder(), dec = new TextDecoder();
const ready = fetch('quod.wasm')
  .then(r => { if (!r.ok) throw new Error('quod.wasm is missing. Run scripts/build-web.sh.'); return r.arrayBuffer(); })
  .then(b => WebAssembly.instantiate(b, {}))
  .then(m => { wasm = m.instance.exports; });
function call(name, text) {
  const b = enc.encode(text);
  const p = wasm.quod_input(b.length);
  new Uint8Array(wasm.memory.buffer, p, b.length).set(b);
  const r = wasm[name]();
  const n = new DataView(wasm.memory.buffer).getUint32(r, true);
  return JSON.parse(dec.decode(new Uint8Array(wasm.memory.buffer, r + 4, n)));
}
onmessage = async ({ data }) => {
  try {
    await ready;
    const t = performance.now();
    const out = call(data.kind === 'preview' ? 'quod_preview' : 'quod_answer', data.text);
    postMessage({ id: data.id, out, ms: performance.now() - t });
  } catch (e) {
    postMessage({ id: data.id, crash: String(e && e.message || e) });
  }
};
