// A worker that unpacks one part of the engine while it comes in, and gives it to the browser to compile as it goes. What it
// unpacks with is unpack.wasm, from crates/quod-unpack, which also says how a part is packed.
// A saved notebook has no file to start a worker from: it makes one from the text of this function.
'use strict';
const QuodUnpack = () => {
  const KEEP = 'quod-engine', WASM = { headers: { 'Content-Type': 'application/wasm' } };
  let tool, name, at = 0, out = null, line = Promise.resolve(), over = false, parts = [];
  /** Begins with the first bytes of the file. They have a number made from the module: with it, a copy that an earlier visit unpacked is found again. */
  async function begin(b) {
    const number = [...b.subarray(4, 12)].map(v => v.toString(16).padStart(2, '0')).join(''), key = `${name}-${number}`;
    const kept = name && self.caches ? await caches.open(KEEP).catch(() => null) : null, old = await kept?.match(key);
    if (old) {
      try { postMessage({ module: await WebAssembly.compileStreaming(old) }); postMessage({ over: true }); over = true; return; } catch { await kept.delete(key); }
    }
    const all = new ReadableStream({ start(c) { out = c; } });
    WebAssembly.compileStreaming(new Response(all, WASM)).then(async module => {
      postMessage({ module });
      if (kept) {
        for (const k of await kept.keys()) if (k.url.includes(`/${name}-`)) await kept.delete(k);
        await kept.put(key, new Response(new Blob(parts), WASM)).catch(() => { /* no room */ });
      }
      postMessage({ over: true });
    }, e => postMessage({ error: e.message }));
  }
  /** The next bytes of the file, as many as came. */
  async function take(b) {
    if (over) return;
    if (!out) await begin(b);
    if (over) return;
    const room = tool.room(b.length); // the memory may grow, and is another one then
    new Uint8Array(tool.memory.buffer, room, b.length).set(b);
    for (let n; (n = tool.block()); at += n) {
      const piece = new Uint8Array(tool.memory.buffer, tool.module() + at, n).slice();
      if (name) parts.push(piece);
      out.enqueue(piece);
    }
  }
  function end() {
    if (over) return;
    if (at && tool.done() === at) out.close(); else { postMessage({ error: 'It did not come whole.' }); out?.error(new Error()); }
  }
  onmessage = ({ data }) => {
    line = line.then(async () => {
      if (data.tool) { name = data.keep; tool = new WebAssembly.Instance(data.tool).exports; } else if (data.end) end(); else await take(data);
    }).catch(e => postMessage({ error: e.message }));
  };
};
if (typeof document === 'undefined') QuodUnpack();
